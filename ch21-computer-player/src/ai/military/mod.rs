//! The AI's army, driven by a state machine:
//!
//! ```text
//!              army big enough            wave mostly lost
//!  Gathering ───────────────────> Attacking ─────────────────> Retreating
//!      ^                                                           │
//!      └──────────────────────── regrouped ────────────────────────┘
//!
//!  any state ── enemies at the base ──> Defending ── base clear ──> Gathering
//! ```
//!
//! Every wave is bigger than the last. Hovertanks don't join the waves:
//! they raid on their own, straight across the canals.
//!
//! [`army`] observes the units, [`tactics`] gives the orders of each state.

mod army;
mod tactics;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::{AiPlayer, home, time_to_think};
use crate::TILE_SIZE;
use crate::map::Grid;
use crate::units::{Locomotion, Team};
use army::{
    Fighters, Structures, attack_target, observe, soldiers_of, threats,
};
use tactics::Field;

/// The army thinks twice per second, whatever the difficulty: it must react
/// to fights quickly.
const THINK_SECONDS: f32 = 0.5;
/// Enemies this close to the base make the AI defend.
const DEFENSE_RADIUS: f32 = 12.0 * TILE_SIZE;
/// The rally point is this far from the base, towards the map center.
const RALLY_DISTANCE: f32 = 6.0 * TILE_SIZE;
/// Units within this distance of the rally point have regrouped.
const REGROUP_RADIUS: f32 = 6.0 * TILE_SIZE;
/// A retreat ends after this long even if some units are still walking.
const MAX_RETREAT_SECONDS: f32 = 20.0;
/// Hovertanks raid in groups at least this big.
const RAID_SIZE: usize = 2;

/// What the computer's army is doing: the states of its state machine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MilitaryState {
    Gathering,
    Attacking { wave_size: usize },
    Retreating,
    Defending,
}

/// A unit sent with the current attack wave.
#[derive(Component)]
pub struct WaveMember;

/// A hovertank sent on a raid.
#[derive(Component)]
pub struct Raider;

/// What the AI observes before choosing its next state.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Situation {
    /// Supply of the army at home (not raiders, not the current wave).
    army_supply: u32,
    /// Number of units at home.
    army_units: usize,
    wave_threshold: u32,
    enemies_at_base: bool,
    /// Members of the current wave still alive.
    wave_alive: usize,
    regrouped: bool,
    /// Seconds spent in the current state.
    state_time: f32,
}

/// The state machine, as a pure function: easy to read and to change.
pub(super) fn next_state(
    state: MilitaryState,
    situation: &Situation,
) -> MilitaryState {
    use MilitaryState::*;
    if situation.enemies_at_base {
        return Defending;
    }
    match state {
        Defending => Gathering,
        Gathering if situation.army_supply >= situation.wave_threshold => {
            Attacking {
                wave_size: situation.army_units,
            }
        }
        Gathering => Gathering,
        // Retreat when fewer than 40% of the wave is left.
        Attacking { wave_size }
            if situation.wave_alive * 10 < wave_size * 4 =>
        {
            Retreating
        }
        Attacking { wave_size } => Attacking { wave_size },
        Retreating
            if situation.regrouped
                || situation.state_time > MAX_RETREAT_SECONDS =>
        {
            Gathering
        }
        Retreating => Retreating,
    }
}

/// What the AI's army reads and orders: Bevy fills every field, as if each
/// were a parameter of the system.
#[derive(SystemParam)]
pub struct AiArmy<'w, 's> {
    commands: Commands<'w, 's>,
    grid: Res<'w, Grid>,
    fighters: Fighters<'w, 's>,
    mobile:
        Query<'w, 's, (&'static Transform, &'static Team), With<Locomotion>>,
    structures: Structures<'w, 's>,
}

/// The AI's army: observe the situation, choose the next state, act on it.
pub fn manage_army(
    time: Res<Time>,
    mut elapsed: Local<f32>,
    mut ais: Query<&mut AiPlayer>,
    mut army: AiArmy,
) {
    let Some(delta) =
        time_to_think(&mut elapsed, time.delta_secs(), THINK_SECONDS)
    else {
        return;
    };
    for mut ai in &mut ais {
        army.take_turn(&mut ai, delta);
    }
}

/// Moves the AI's state machine one step, `delta` seconds after the last:
/// true if it entered a new state.
fn advance_state(ai: &mut AiPlayer, situation: &Situation, delta: f32) -> bool {
    let previous = ai.state;
    let state = next_state(previous, situation);
    if state == MilitaryState::Gathering
        && previous == MilitaryState::Retreating
    {
        // Every wave is bigger than the last.
        ai.wave_threshold += ai.settings.wave_growth;
    }
    if state == previous {
        ai.state_time += delta;
        return false;
    }
    ai.state = state;
    ai.state_time = 0.0;
    true
}

impl AiArmy<'_, '_> {
    /// One turn of one AI player's army.
    fn take_turn(&mut self, ai: &mut AiPlayer, delta: f32) {
        let team = ai.team;
        let Some(home) = self.home(team) else {
            return; // No base left.
        };
        let rally = *ai.rally.get_or_insert_with(|| self.rally_point(home));
        let soldiers = soldiers_of(&self.fighters, team);
        let threats = threats(&self.mobile, team, home);
        let situation = observe(
            &soldiers,
            &threats,
            rally,
            ai.wave_threshold,
            ai.state_time,
        );
        let entered = advance_state(ai, &situation, delta);
        let field = Field {
            soldiers: &soldiers,
            threats: &threats,
            rally,
            target: attack_target(&self.structures, team, home),
            entered,
        };
        self.give_orders(ai.state, &field);
    }

    /// The orders of `state`; hovertanks raid unless the base is attacked.
    fn give_orders(&mut self, state: MilitaryState, field: &Field) {
        let (commands, grid) = (&mut self.commands, &self.grid);
        match state {
            MilitaryState::Defending => tactics::defend(commands, grid, field),
            MilitaryState::Gathering => tactics::gather(commands, grid, field),
            MilitaryState::Attacking { .. } => {
                tactics::attack(commands, grid, field)
            }
            MilitaryState::Retreating => {
                tactics::retreat(commands, grid, field)
            }
        }
        if state != MilitaryState::Defending {
            tactics::raid(commands, grid, field);
        }
    }

    /// The center of the team's base, if it has one.
    fn home(&self, team: Team) -> Option<Vec2> {
        let footprints = self
            .structures
            .iter()
            .map(|(_, team, kind, footprint)| (*team, *kind, *footprint));
        home(footprints, team)
    }

    /// Where the army gathers: in front of the base, towards the center of
    /// the map.
    fn rally_point(&self, home: Vec2) -> Vec2 {
        let towards_center =
            (self.grid.world_size() / 2.0 - home).normalize_or_zero();
        home + towards_center * RALLY_DISTANCE
    }
}
