//! Combat: choosing targets, chasing them, firing, damage and death.
//!
//! The work is split into small systems that talk through *messages*: a
//! projectile that lands writes a [`Hit`], the damage system reads hits and
//! writes [`Died`] for the units it kills, and other systems react to deaths
//! (explosions now, score and sounds later) without knowing who killed whom.

mod damage;
mod effects;
mod health_bars;
mod targeting;
mod weapons;

use bevy::prelude::*;

use crate::TILE_SIZE;
use crate::map::Grid;
use crate::movement::MovementSystems;
use crate::orders::OrderSystems;
use crate::units::WeaponKind;
use effects::EffectAssets;
pub use effects::{Explosion, Projectile};

/// Idle and attack-moving units notice enemies this far beyond the range of
/// their weapon, and walk up to them.
pub const NOTICE_DISTANCE: f32 = 2.0 * TILE_SIZE;

/// The enemy a unit is shooting at or chasing.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct Target(pub Entity);

/// A projectile reached its target.
#[derive(Message, Clone, Copy, Debug)]
pub struct Hit {
    pub target: Entity,
    pub damage: f32,
    pub weapon: WeaponKind,
}

/// A unit's health dropped to zero. It is despawned by `remove_dead`.
#[derive(Message, Clone, Copy, Debug)]
pub struct Died {
    pub entity: Entity,
    pub position: Vec2,
    pub radius: f32,
}

/// Combat: targets, weapons, damage and death.
pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Hit>()
            .add_message::<Died>()
            .init_resource::<EffectAssets>()
            .add_plugins(health_bars::plugin)
            .add_systems(
                Update,
                // Decide what to do before the units move...
                (
                    targeting::finish_orders,
                    targeting::choose_targets,
                    weapons::chase_targets,
                )
                    .chain()
                    .after(OrderSystems)
                    .before(MovementSystems)
                    .run_if(resource_exists::<Grid>),
            )
            .add_systems(
                Update,
                // ...and shoot after they moved.
                (
                    weapons::fire_weapons,
                    effects::move_projectiles,
                    damage::apply_hits,
                    damage::remove_dead,
                )
                    .chain()
                    .after(MovementSystems),
            )
            .add_systems(Update, effects::animate_explosions);
    }
}

/// The distance between a unit at `from` and the edge of a target at `to`.
/// Weapons reach the edge of a target, not its center: a tank is easier to
/// hit than a soldier.
fn gap(from: Vec2, to: Vec2, target_radius: f32) -> f32 {
    (from.distance(to) - target_radius).max(0.0)
}
