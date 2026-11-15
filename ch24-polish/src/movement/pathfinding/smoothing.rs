//! Path smoothing: straight lines across open ground instead of the eight
//! directions of the grid.

use bevy::prelude::*;

use crate::map::{Grid, MovementLayer};

/// Removes the waypoints a unit doesn't need: from each kept cell, it skips
/// ahead to the farthest cell still in a straight line of sight. A* paths
/// follow the eight directions of the grid; smoothed paths go straight
/// across open ground.
pub fn smooth_path(
    grid: &Grid,
    path: &[UVec2],
    layer: MovementLayer,
) -> Vec<UVec2> {
    let Some(&first) = path.first() else {
        return Vec::new();
    };
    let mut smoothed = vec![first];
    let mut anchor = first;
    for window in path.windows(2).skip(1) {
        let (previous, next) = (window[0], window[1]);
        if !line_of_sight(grid, anchor, next, layer) {
            smoothed.push(previous);
            anchor = previous;
        }
    }
    if let [_, .., last] = path {
        smoothed.push(*last);
    }
    smoothed
}

/// Whether the straight segment between the centers of two cells touches
/// only passable cells. It visits every cell the segment passes through; where
/// it crosses a corner exactly, it checks both cells beside the corner.
pub fn line_of_sight(
    grid: &Grid,
    from: UVec2,
    to: UVec2,
    layer: MovementLayer,
) -> bool {
    let passable = |cell: IVec2| {
        grid.cell(cell)
            .is_some_and(|cell| grid.is_passable(cell, layer))
    };
    let delta = to.as_ivec2() - from.as_ivec2();
    let steps = delta.abs();
    let sign = delta.signum();
    let mut cell = from.as_ivec2();
    let (mut done_x, mut done_y) = (0, 0);

    while done_x < steps.x || done_y < steps.y {
        // Compare where the segment crosses the next vertical and the next
        // horizontal grid line: the closer crossing is the next cell.
        let decision = (1 + 2 * done_x) * steps.y - (1 + 2 * done_y) * steps.x;
        if decision == 0 {
            // Exactly through a corner.
            if !passable(cell + IVec2::new(sign.x, 0))
                || !passable(cell + IVec2::new(0, sign.y))
            {
                return false;
            }
            cell += sign;
            done_x += 1;
            done_y += 1;
        } else if decision < 0 {
            cell.x += sign.x;
            done_x += 1;
        } else {
            cell.y += sign.y;
            done_y += 1;
        }
        if !passable(cell) {
            return false;
        }
    }
    true
}
