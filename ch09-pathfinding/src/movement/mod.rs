//! Moving units: right-click orders ([`move_orders`]) and group
//! destinations ([`groups`]), paths ([`pathfinding`], [`steering`]), and a
//! simple [`separation`] that keeps units from standing on top of each other.

mod groups;
mod move_orders;
pub mod pathfinding;
mod separation;
mod steering;

use std::collections::VecDeque;

use bevy::prelude::*;

use crate::camera::CameraSystems;
use crate::map::{Grid, MovementLayer};
use pathfinding::{find_path, smooth_path};

/// The points a unit still has to walk through, in world coordinates. The
/// last one is its destination; the component is removed on arrival.
#[derive(Component, Debug, Default)]
pub struct Path(pub VecDeque<Vec2>);

/// Paths, steering and separation of the units.
pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                move_orders::issue_move_orders.after(CameraSystems),
                steering::follow_paths,
                separation::separate_units,
            )
                .chain()
                .run_if(resource_exists::<Grid>),
        )
        .add_systems(
            Update,
            (
                move_orders::draw_move_markers,
                steering::draw_selected_paths,
            ),
        );
    }
}

/// The waypoints from `position` to `destination`, or `None` if there is no
/// way there.
fn plan_route(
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
