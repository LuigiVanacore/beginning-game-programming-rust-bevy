//! Combat, first half: armed units choose targets and chase them into the
//! range of their weapon. Firing, damage and death come in chapter 11.

mod targeting;
mod weapons;

use bevy::prelude::*;

use crate::TILE_SIZE;
use crate::map::Grid;
use crate::movement::MovementSystems;
use crate::orders::OrderSystems;

/// Idle and attack-moving units notice enemies this far beyond the range of
/// their weapon, and walk up to them.
const NOTICE_DISTANCE: f32 = 2.0 * TILE_SIZE;

/// The enemy a unit is shooting at or chasing.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct Target(pub Entity);

/// Combat: targets and chasing.
pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            // Decide what to do before the units move.
            (
                targeting::finish_orders,
                targeting::choose_targets,
                weapons::chase_targets,
            )
                .chain()
                .after(OrderSystems)
                .before(MovementSystems)
                .run_if(resource_exists::<Grid>),
        );
    }
}

/// The distance between a unit at `from` and the edge of a target at `to`.
/// Weapons reach the edge of a target, not its center: a tank is easier to
/// hit than a soldier.
fn gap(from: Vec2, to: Vec2, target_radius: f32) -> f32 {
    (from.distance(to) - target_radius).max(0.0)
}
