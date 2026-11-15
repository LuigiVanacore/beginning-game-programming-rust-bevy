//! The computer player.
//!
//! The AI plays by the player's rules: it pays for what it builds, it trains
//! units through the same queues, and it moves its army with the same
//! [`Order`](crate::orders::Order)s. It sees the whole map (there is no fog
//! of war yet), but it has no other advantage.
//!
//! It works in three layers, each a system that thinks a few times per
//! second instead of every frame:
//!
//! - [`economy`]: workers harvest, more workers, generators before the
//!   supply runs out, new structures;
//! - [`production`]: an army whose mix answers the enemy's;
//! - [`military`]: a state machine, `Gathering -> Attacking -> Retreating`,
//!   with defense of the base and hovertank raids across the canals.

mod economy;
mod military;
mod production;

use bevy::prelude::*;

use crate::game_state::{GameState, InMatch};
use crate::movement::MovementSystems;
use crate::orders::OrderSystems;
use crate::structures::{
    Footprint, MatchStarted, Producer, StructureKind, UnderConstruction,
};
use crate::units::Team;
pub use military::MilitaryState;

/// The finished structures that train units, with their queues.
type Producers<'w, 's> = Query<
    'w,
    's,
    (&'static Team, &'static StructureKind, &'static mut Producer),
    Without<UnderConstruction>,
>;

/// How strong the computer is. It never cheats: a stronger AI just thinks
/// more often and plans bigger.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
}

/// The numbers behind a difficulty.
#[derive(Clone, Copy, Debug)]
pub struct AiSettings {
    /// Seconds between two decisions.
    pub think_seconds: f32,
    /// How many workers the AI wants.
    pub worker_target: usize,
    /// The army supply that launches the first attack.
    pub first_wave: u32,
    /// How much bigger every next wave is.
    pub wave_growth: u32,
    pub max_turrets: usize,
}

impl Difficulty {
    /// The numbers that make the computer player stronger or weaker.
    pub fn settings(self) -> AiSettings {
        match self {
            Difficulty::Easy => AiSettings {
                think_seconds: 2.0,
                worker_target: 8,
                first_wave: 10,
                wave_growth: 4,
                max_turrets: 1,
            },
            Difficulty::Normal => AiSettings {
                think_seconds: 1.0,
                worker_target: 12,
                first_wave: 12,
                wave_growth: 6,
                max_turrets: 2,
            },
            Difficulty::Hard => AiSettings {
                think_seconds: 0.5,
                worker_target: 16,
                first_wave: 14,
                wave_growth: 8,
                max_turrets: 3,
            },
        }
    }
}

/// The teams played by the computer. The game sets red; an example can set
/// both, and watch the computer play against itself.
#[derive(Resource, Clone, Debug)]
pub struct AiTeams(pub Vec<Team>);

impl Default for AiTeams {
    fn default() -> Self {
        AiTeams(vec![Team::Red])
    }
}

/// A computer player, as an entity: its memory between two decisions.
#[derive(Component, Debug)]
#[require(InMatch = DespawnOnExit(GameState::Match))]
pub struct AiPlayer {
    pub team: Team,
    pub settings: AiSettings,
    pub state: MilitaryState,
    /// The army supply that launches the next attack.
    pub wave_threshold: u32,
    /// Where new units gather, between the base and the center of the map.
    pub rally: Option<Vec2>,
    /// Time spent in the current military state.
    pub state_time: f32,
}

/// The computer player.
pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Difficulty>()
            .init_resource::<AiTeams>()
            .add_systems(
                Update,
                spawn_ai_players
                    .run_if(resource_added::<MatchStarted>)
                    .before(OrderSystems),
            )
            .add_systems(
                Update,
                (
                    economy::manage_economy,
                    production::manage_production,
                    military::manage_army,
                )
                    .chain()
                    .after(OrderSystems)
                    .before(MovementSystems)
                    .run_if(resource_exists::<MatchStarted>),
            );
    }
}

fn spawn_ai_players(
    mut commands: Commands,
    teams: Res<AiTeams>,
    difficulty: Res<Difficulty>,
) {
    let settings = difficulty.settings();
    for &team in &teams.0 {
        commands.spawn(AiPlayer {
            team,
            settings,
            state: MilitaryState::Gathering,
            wave_threshold: settings.first_wave,
            rally: None,
            state_time: 0.0,
        });
    }
}

/// The center of a team's main base: its first command center, or any of
/// its structures if the command centers are gone.
fn home(
    structures: impl Iterator<Item = (Team, StructureKind, Footprint)>,
    team: Team,
) -> Option<Vec2> {
    let own: Vec<(StructureKind, Footprint)> = structures
        .filter(|(owner, ..)| *owner == team)
        .map(|(_, kind, footprint)| (kind, footprint))
        .collect();
    own.iter()
        .find(|(kind, _)| *kind == StructureKind::CommandCenter)
        .or(own.first())
        .map(|(_, footprint)| footprint.center())
}

/// True when the AI systems should think this frame: the shortest think
/// period among the AI players has passed. Never true without AI players.
fn ready_to_think<'a>(
    ais: impl IntoIterator<Item = &'a AiPlayer>,
    elapsed: &mut f32,
    delta: f32,
) -> bool {
    ais.into_iter()
        .map(|ai| ai.settings.think_seconds)
        .reduce(f32::min)
        .is_some_and(|period| time_to_think(elapsed, delta, period).is_some())
}

/// A timer shared by the AI systems: once `period` has passed, the time
/// since it last fired, and the counter starts again.
fn time_to_think(elapsed: &mut f32, delta: f32, period: f32) -> Option<f32> {
    *elapsed += delta;
    if *elapsed < period {
        return None;
    }
    Some(std::mem::take(elapsed))
}
