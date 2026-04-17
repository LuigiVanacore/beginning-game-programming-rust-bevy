//! Walking along paths: units move from waypoint to waypoint.

use bevy::prelude::*;

use super::Path;
use crate::selection::Selected;
use crate::units::Locomotion;

const ROUTE_COLOR: Color = Color::srgba(0.3, 1.0, 0.4, 0.35);

/// Moves every unit along its path, and removes the path on arrival.
pub(super) fn follow_paths(
    mut commands: Commands,
    time: Res<Time>,
    mut units: Query<(
        Entity,
        &mut Transform,
        &mut Sprite,
        &Locomotion,
        &mut Path,
    )>,
) {
    for (entity, mut transform, mut sprite, locomotion, mut path) in &mut units
    {
        let budget = locomotion.speed * time.delta_secs();
        let start = transform.translation.truncate();
        let (position, west) = walk(start, &mut path, budget);
        transform.translation = position.extend(transform.translation.z);
        // Units are drawn facing east: flip the ones going west. Write only
        // on a change: any write marks the sprite as changed, and Bevy then
        // updates what depends on it.
        if let Some(west) = west
            && sprite.flip_x != west
        {
            sprite.flip_x = west;
        }
        if path.0.is_empty() {
            commands.entity(entity).remove::<Path>();
        }
    }
}

/// Walks `budget` world units along `path` from `position`: the unit may
/// reach a waypoint and keep going towards the next one. Returns the new
/// position, and whether the last step went west (if it moved at all).
fn walk(
    mut position: Vec2,
    path: &mut Path,
    mut budget: f32,
) -> (Vec2, Option<bool>) {
    let mut west = None;
    while budget > 0.0 {
        let Some(&waypoint) = path.0.front() else {
            break;
        };
        let to_waypoint = waypoint - position;
        let distance = to_waypoint.length();
        if distance > 0.01 {
            west = Some(to_waypoint.x < 0.0);
        }
        if distance <= budget {
            position = waypoint;
            budget -= distance;
            path.0.pop_front();
        } else {
            position += to_waypoint / distance * budget;
            budget = 0.0;
        }
    }
    (position, west)
}

/// Draws the route of the selected units: the player sees where they are
/// going, and we see what A* found.
pub(super) fn draw_selected_paths(
    units: Query<(&Transform, &Path), With<Selected>>,
    mut gizmos: Gizmos,
) {
    for (transform, path) in &units {
        let start = transform.translation.truncate();
        gizmos.linestrip_2d(
            std::iter::once(start).chain(path.0.iter().copied()),
            ROUTE_COLOR,
        );
    }
}
