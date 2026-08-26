//! Moving units: group destinations ([`groups`]), paths ([`pathfinding`],
//! [`steering`]), and a simple [`separation`] that keeps units from standing
//! on top of each other.

mod groups;
pub mod pathfinding;
mod separation;
mod steering;

use std::collections::VecDeque;

use bevy::prelude::*;

use crate::TILE_SIZE;
use crate::map::{Grid, MovementLayer};
pub use groups::group_destinations;
use pathfinding::{find_path, smooth_path};

/// How close a worker walks to what it works on, a deposit, a drop-off or
/// a site: from the worker's center to the border of the target.
pub const WORK_REACH: f32 = TILE_SIZE * 1.25;

/// The points a unit still has to walk through, in world coordinates. The
/// last one is its destination; the component is removed on arrival.
#[derive(Component, Debug, Default)]
pub struct Path(pub VecDeque<Vec2>);

/// The systems that move units along their paths. Systems that give orders
/// or set paths run before this set.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct MovementSystems;

/// Paths, steering and separation of the units.
pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                steering::replan_blocked_paths,
                steering::follow_paths,
                separation::separate_units,
            )
                .chain()
                .in_set(MovementSystems)
                .run_if(resource_exists::<Grid>),
        )
        .add_systems(Update, steering::draw_selected_paths);
    }
}

/// The waypoints from `position` to `destination`, or `None` if there is no
/// way there.
pub fn plan_route(
    grid: &Grid,
    position: Vec2,
    destination: Vec2,
    layer: MovementLayer,
) -> Option<Path> {
    let start = grid.world_to_cell(position)?;
    let goal = grid.world_to_cell(destination)?;
    let cells = find_path(grid, start, goal, layer)?;
    let cells = smooth_path(grid, &cells, layer);
    // The first cell is the one the unit stands on: it doesn't need to walk
    // to its center first.
    let mut waypoints: VecDeque<Vec2> = cells
        .iter()
        .skip(1)
        .map(|&cell| grid.cell_center(cell))
        .collect();
    if waypoints.is_empty() {
        // Already in the destination cell: walk to its center.
        waypoints.push_back(destination);
    }
    Some(Path(waypoints))
}

/// Keeps a unit heading for `goal_cell`, planning a new route only when the
/// goal changed: called every frame by systems that chase moving targets,
/// it must not run A* every frame. A unit already in the goal cell walks to
/// its center and stops there.
pub fn head_towards(
    commands: &mut Commands,
    grid: &Grid,
    unit: Entity,
    position: Vec2,
    goal_cell: UVec2,
    layer: MovementLayer,
    path: Option<&Path>,
) {
    let path_end = path
        .and_then(|path| path.0.back())
        .and_then(|&end| grid.world_to_cell(end));
    if path_end == Some(goal_cell) {
        return; // Already on the way.
    }
    let center = grid.cell_center(goal_cell);
    if grid.world_to_cell(position) == Some(goal_cell)
        && position.distance(center) < 2.0
    {
        return; // Arrived.
    }
    match plan_route(grid, position, center, layer) {
        Some(new_path) => commands.entity(unit).insert(new_path),
        None => commands.entity(unit).remove::<Path>(),
    };
}

/// The cell from which a unit at `from` should approach something standing at
/// `target` with the given radius: a free cell next to it, on the unit's side.
/// Used to walk up to crystals and buildings, whose own cells are blocked.
pub fn approach_cell(
    grid: &Grid,
    target: Vec2,
    radius: f32,
    from: Vec2,
    layer: MovementLayer,
) -> Option<UVec2> {
    let direction = (from - target).try_normalize().unwrap_or(Vec2::NEG_Y);
    let point = target + direction * (radius + TILE_SIZE * 0.5);
    let cell = grid
        .world_to_cell(point)
        .or_else(|| grid.world_to_cell(target))?;
    grid.nearest_passable(cell, layer)
}

/// Brings a unit within `reach` of the edge of something at `target` with
/// the given radius, like a worker going to a deposit or a site. Returns
/// true once it is there, and stops it; until then it walks to a free cell
/// beside the target, on its own side.
pub fn walk_within(
    commands: &mut Commands,
    grid: &Grid,
    (unit, position, layer): (Entity, Vec2, MovementLayer),
    path: Option<&Path>,
    (target, radius): (Vec2, f32),
    reach: f32,
) -> bool {
    if (position.distance(target) - radius).max(0.0) <= reach {
        if path.is_some() {
            commands.entity(unit).remove::<Path>();
        }
        return true;
    }
    if let Some(cell) = approach_cell(grid, target, radius, position, layer) {
        head_towards(commands, grid, unit, position, cell, layer, path);
    }
    false
}
