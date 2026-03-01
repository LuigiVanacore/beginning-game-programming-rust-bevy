//! Moving units: group destinations ([`groups`]), paths ([`pathfinding`],
//! [`steering`]), and a simple [`separation`] that keeps units from standing
//! on top of each other.

mod groups;
pub mod pathfinding;
mod separation;
mod steering;

use std::collections::VecDeque;

use bevy::prelude::*;

use crate::map::{Grid, MovementLayer};
pub use groups::group_destinations;
use pathfinding::{find_path, smooth_path};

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
            (steering::follow_paths, separation::separate_units)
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
