//! Getting in range and firing: units chase their target until it is in
//! range, then face it and shoot whenever the weapon is ready.

use bevy::prelude::*;

use super::effects::{EffectAssets, spawn_projectile};
use super::{Target, gap};
use crate::map::{Grid, MovementLayer};
use crate::movement::{Path, approach_cell, head_towards};
use crate::orders::Order;
use crate::units::{Body, Locomotion, Weapon};

/// Units with a target out of range walk towards it; in range, they stop to
/// shoot. Attack-moving units with no target walk on to their destination.
pub(super) fn chase_targets(
    mut commands: Commands,
    grid: Res<Grid>,
    fighters: Query<(
        Entity,
        &Transform,
        &Locomotion,
        &Weapon,
        &Order,
        Option<&Target>,
        Option<&Path>,
    )>,
    bodies: Query<(&Transform, &Body)>,
) {
    for (entity, transform, locomotion, weapon, order, target, path) in
        &fighters
    {
        let position = transform.translation.truncate();
        let layer = locomotion.layer;
        let goal = match target.map(|target| bodies.get(target.0)) {
            Some(Ok((target_transform, target_body))) => {
                let target_position = target_transform.translation.truncate();
                let radius = target_body.radius;
                if gap(position, target_position, radius) <= weapon.stats.range
                {
                    if path.is_some() {
                        commands.entity(entity).remove::<Path>();
                    }
                    continue;
                }
                // A free cell beside the target, on the unit's side: the
                // cell nearest to a structure's center may be behind it.
                approach_cell(&grid, target_position, radius, position, layer)
            }
            Some(Err(_)) => continue,
            None => attack_move_goal(&grid, order, layer),
        };
        if let Some(goal) = goal {
            head_towards(
                &mut commands,
                &grid,
                entity,
                position,
                goal,
                layer,
                path,
            );
        }
    }
}

/// Where an attack-moving unit with no target walks. The destination may
/// be on a cell the unit can't enter (a structure, a canal): it aims for
/// the nearest one it can.
fn attack_move_goal(
    grid: &Grid,
    order: &Order,
    layer: MovementLayer,
) -> Option<UVec2> {
    let Order::AttackMove { destination } = *order else {
        return None;
    };
    grid.world_to_cell(destination)
        .and_then(|cell| grid.nearest_passable(cell, layer))
}

/// Units shoot at their target when it is in range and the weapon is ready.
pub(super) fn fire_weapons(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<EffectAssets>,
    mut fighters: Query<(&Transform, &mut Weapon, &Target, &mut Sprite)>,
    bodies: Query<(&Transform, &Body)>,
) {
    for (transform, mut weapon, target, sprite) in &mut fighters {
        weapon.cooldown_left =
            (weapon.cooldown_left - time.delta_secs()).max(0.0);
        let Ok((target_transform, target_body)) = bodies.get(target.0) else {
            continue;
        };
        let position = transform.translation.truncate();
        let target_position = target_transform.translation.truncate();
        if gap(position, target_position, target_body.radius)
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
