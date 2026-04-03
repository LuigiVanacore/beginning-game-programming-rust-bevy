//! Getting in range and firing: units chase their target until it is in
//! range, then face it and shoot whenever the weapon is ready.

use bevy::prelude::*;

use super::effects::{EffectAssets, spawn_projectile};
use super::{Target, gap};
use crate::map::{Grid, MovementLayer};
use crate::movement::{Path, plan_route};
use crate::orders::Order;
use crate::units::{UnitKind, Weapon};

/// Units with a target out of range walk towards it; in range, they stop to
/// shoot. Attack-moving units with no target walk on to their destination.
pub(super) fn chase_targets(
    mut commands: Commands,
    grid: Res<Grid>,
    fighters: Query<(
        Entity,
        &Transform,
        &UnitKind,
        &Weapon,
        &Order,
        Option<&Target>,
        Option<&Path>,
    )>,
    bodies: Query<(&Transform, &UnitKind)>,
) {
    for (entity, transform, kind, weapon, order, target, path) in &fighters {
        let position = transform.translation.truncate();
        let goal = match target.map(|target| bodies.get(target.0)) {
            Some(Ok((target_transform, target_kind))) => {
                let target_position = target_transform.translation.truncate();
                let radius = target_kind.radius();
                if gap(position, target_position, radius) <= weapon.stats.range
                {
                    if path.is_some() {
                        commands.entity(entity).remove::<Path>();
                    }
                    continue;
                }
                target_position
            }
            Some(Err(_)) => continue,
            None => match *order {
                Order::AttackMove { destination } => destination,
                _ => continue,
            },
        };
        let walker = (entity, position, kind.movement_layer());
        head_for(&mut commands, &grid, walker, goal, path, target.is_some());
    }
}

/// Keeps a unit heading for `goal`, planning a new route only when the goal
/// moved to another cell: planning every frame would waste time on the same
/// path. A unit that isn't chasing anyone stops once it is in the goal cell.
fn head_for(
    commands: &mut Commands,
    grid: &Grid,
    (unit, position, layer): (Entity, Vec2, MovementLayer),
    goal: Vec2,
    path: Option<&Path>,
    chasing: bool,
) {
    let Some(goal_cell) = grid
        .world_to_cell(goal)
        .and_then(|cell| grid.nearest_passable(cell, layer))
    else {
        return;
    };
    let current_end = path
        .and_then(|path| path.0.back())
        .and_then(|&end| grid.world_to_cell(end));
    let arrived = !chasing && grid.world_to_cell(position) == Some(goal_cell);
    if current_end == Some(goal_cell) || arrived {
        return;
    }
    match plan_route(grid, position, grid.cell_center(goal_cell), layer) {
        Some(new_path) => commands.entity(unit).insert(new_path),
        None => commands.entity(unit).remove::<Path>(),
    };
}

/// Units shoot at their target when it is in range and the weapon is ready.
pub(super) fn fire_weapons(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<EffectAssets>,
    mut fighters: Query<(&Transform, &mut Weapon, &Target, &mut Sprite)>,
    bodies: Query<(&Transform, &UnitKind)>,
) {
    for (transform, mut weapon, target, sprite) in &mut fighters {
        weapon.cooldown_left =
            (weapon.cooldown_left - time.delta_secs()).max(0.0);
        let Ok((target_transform, target_kind)) = bodies.get(target.0) else {
            continue;
        };
        let position = transform.translation.truncate();
        let target_position = target_transform.translation.truncate();
        if gap(position, target_position, target_kind.radius())
            > weapon.stats.range
        {
            continue;
        }
        // Face the target, even when the gun is still reloading.
        face(sprite, target_position.x < position.x);
        if weapon.cooldown_left > 0.0 {
            continue;
        }
        weapon.cooldown_left = weapon.stats.cooldown;
        spawn_projectile(
            &mut commands,
            &assets,
            position,
            target.0,
            weapon.stats,
        );
    }
}

/// Flips a sprite to face west or east.
fn face(mut sprite: Mut<Sprite>, west: bool) {
    if sprite.flip_x != west {
        sprite.flip_x = west;
    }
}
