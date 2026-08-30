//! Walking along paths: units move from waypoint to waypoint, and plan
//! again when a new structure cuts their route.

use bevy::prelude::*;

use super::pathfinding::line_of_sight;
use super::{Path, plan_route};
use crate::map::{Grid, MovementLayer};
use crate::selection::Selected;
use crate::units::Locomotion;

const ROUTE_COLOR: Color = Color::srgba(0.3, 1.0, 0.4, 0.35);

/// Plans again the routes that a new structure cuts: units must not walk
/// through a building placed across their path. Only on the frames when the
/// grid changes.
pub(super) fn replan_blocked_paths(
    grid: Res<Grid>,
    mut units: Query<(&Transform, &Locomotion, &mut Path)>,
) {
    if !grid.is_changed() {
        return;
    }
    for (transform, locomotion, mut path) in &mut units {
        let position = transform.translation.truncate();
        let layer = locomotion.layer;
        let Some(&destination) = path.0.back() else {
            continue;
        };
        if route_is_open(&grid, position, &path, layer) {
            continue;
        }
        // A destination under the new building moves to the nearest free
        // cell; with no way there, the path empties and the unit stops.
        let route = grid
            .world_to_cell(destination)
            .and_then(|cell| grid.nearest_passable(cell, layer))
            .and_then(|cell| {
                plan_route(&grid, position, grid.cell_center(cell), layer)
            });
        path.0 = route.map(|route| route.0).unwrap_or_default();
    }
}

/// Whether the straight legs from the unit to each waypoint in turn are
/// still free, and the destination can still be stood on.
fn route_is_open(
    grid: &Grid,
    position: Vec2,
    path: &Path,
    layer: MovementLayer,
) -> bool {
    let cells: Option<Vec<UVec2>> = std::iter::once(position)
        .chain(path.0.iter().copied())
        .map(|point| grid.world_to_cell(point))
        .collect();
    // A waypoint off the map: leave the path alone.
    let Some(cells) = cells else {
        return true;
    };
    let open = cells
        .windows(2)
        .all(|leg| line_of_sight(grid, leg[0], leg[1], layer));
    open && grid.is_passable(cells[cells.len() - 1], layer)
}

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
