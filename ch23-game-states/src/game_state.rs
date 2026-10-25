//! The flow of the game, as Bevy states:
//!
//! ```text
//! Loading ──> Menu ──> Match ──> (Menu, or Match again)
//!                        │
//!                        └─ MatchState: Running <──> Paused
//!                                          │
//!                                          └──> Over (victory or defeat)
//! ```
//!
//! Everything that belongs to a match (units, structures, the map itself)
//! carries [`DespawnOnExit`]`(GameState::Match)`, usually as a required
//! component: leaving the match despawns it all, and each plugin resets its
//! own resources in `OnExit(GameState::Match)`. "Play again" is just
//! entering the `Match` state again.

use bevy::prelude::*;

use crate::atlas::SpriteAtlas;
use crate::map::Grid;
use crate::stats::Stats;
use crate::structures::{MatchStarted, StructureKind};
use crate::units::{PLAYER_TEAM, Team};

/// The screens of the game.
#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameState {
    /// Waiting for the game data (the map is built into the program).
    #[default]
    Loading,
    Menu,
    Match,
}

/// What is happening inside a match. It exists only while the game is in
/// [`GameState::Match`].
#[derive(SubStates, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[source(GameState = GameState::Match)]
pub enum MatchState {
    #[default]
    Running,
    Paused,
    /// Someone won: the match stays on screen, frozen, under the result.
    Over,
}

/// The despawn marker of everything that lives only during a match. Match
/// components require it, for example:
/// `#[require(InMatch = DespawnOnExit(GameState::Match))]`.
pub type InMatch = DespawnOnExit<GameState>;

/// How the match ended, for the player.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchResult {
    Victory,
    Defeat,
}

/// When true, the menu starts a match at once. Examples use it to skip the
/// menu.
#[derive(Resource, Default)]
pub struct AutoStart(pub bool);

/// The game's states, and what happens when they change.
pub struct GameStatePlugin;

impl Plugin for GameStatePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .add_sub_state::<MatchState>()
            .init_resource::<AutoStart>()
            .add_systems(
                Update,
                finish_loading.run_if(in_state(GameState::Loading)),
            )
            .add_systems(Update, auto_start.run_if(in_state(GameState::Menu)))
            .add_systems(
                Update,
                toggle_pause.run_if(in_state(GameState::Match)),
            )
            .add_systems(
                Update,
                check_victory
                    .run_if(in_state(MatchState::Running))
                    .run_if(resource_exists::<MatchStarted>),
            )
            // Pausing freezes the virtual clock: every system that moves
            // things uses its delta, so the whole simulation stops at once.
            .add_systems(OnEnter(MatchState::Paused), freeze_time)
            .add_systems(OnExit(MatchState::Paused), unfreeze_time)
            .add_systems(OnEnter(MatchState::Over), freeze_time)
            .add_systems(
                OnExit(GameState::Match),
                (unfreeze_time, forget_result),
            );
    }
}

/// The menu needs the game data, and shows the map behind it: the map's
/// cells and the sprite sheet that draws them.
fn finish_loading(
    stats: Option<Res<Stats>>,
    grid: Option<Res<Grid>>,
    atlas: Res<SpriteAtlas>,
    asset_server: Res<AssetServer>,
    mut next: ResMut<NextState<GameState>>,
) {
    if stats.is_some()
        && grid.is_some()
        && asset_server.is_loaded(&atlas.image)
    {
        next.set(GameState::Menu);
    }
}

fn auto_start(
    mut auto: ResMut<AutoStart>,
    grid: Option<Res<Grid>>,
    mut next: ResMut<NextState<GameState>>,
) {
    if auto.0 && grid.is_some() {
        auto.0 = false;
        next.set(GameState::Match);
    }
}

/// P pauses and resumes.
fn toggle_pause(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<MatchState>>,
    mut next: ResMut<NextState<MatchState>>,
) {
    if !keys.just_pressed(KeyCode::KeyP) {
        return;
    }
    match state.get() {
        MatchState::Running => next.set(MatchState::Paused),
        MatchState::Paused => next.set(MatchState::Running),
        MatchState::Over => {}
    }
}

/// A team with no structures left has lost.
fn check_victory(
    mut commands: Commands,
    structures: Query<&Team, With<StructureKind>>,
    mut next: ResMut<NextState<MatchState>>,
) {
    let standing = |team: Team| structures.iter().any(|owner| *owner == team);
    let result = if !standing(PLAYER_TEAM) {
        MatchResult::Defeat
    } else if Team::ALL
        .iter()
        .all(|&team| team == PLAYER_TEAM || !standing(team))
    {
        MatchResult::Victory
    } else {
        return;
    };
    info!("match over: {result:?}");
    commands.insert_resource(result);
    next.set(MatchState::Over);
}

fn freeze_time(mut time: ResMut<Time<Virtual>>) {
    time.pause();
}

fn unfreeze_time(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
}

fn forget_result(mut commands: Commands) {
    commands.remove_resource::<MatchResult>();
}
