//! Sending a group: each unit gets its own cell around the target, so the
//! group spreads out instead of piling up.

use std::collections::HashSet;

use bevy::prelude::*;

use crate::map::{Grid, MovementLayer};

/// Chooses where each unit of a group goes when the group is sent to
/// `target`. Each unit gets its own cell around the target, so the group
/// spreads out instead of piling up. Units are `(id, position, layer)`; the
/// result pairs each id with its destination. Units that find no room are
/// left out.
pub(super) fn group_destinations<T: Copy>(
    grid: &Grid,
    units: &[(T, Vec2, MovementLayer)],
    target: Vec2,
) -> Vec<(T, Vec2)> {
    let Some(target_cell) = grid.world_to_cell(target) else {
        return Vec::new();
    };
    let mut destinations = Vec::new();
    // Ground units and hovering units can't always stand on the same cells,
    // so each layer gets its own destinations. `taken` keeps the two groups
    // from choosing the same cells.
    let mut taken = HashSet::new();
    for layer in [MovementLayer::Ground, MovementLayer::Hover] {
        let members: Vec<(T, Vec2)> = units
            .iter()
            .filter(|(_, _, unit_layer)| *unit_layer == layer)
            .map(|&(unit, position, _)| (unit, position))
            .collect();
        if members.is_empty() {
            continue;
        }
        // Clicking on a forest sends the units next to it.
        let Some(goal) = grid.nearest_passable(target_cell, layer) else {
            continue;
        };
        let cells: Vec<UVec2> = grid
            .cells_around(goal, layer, members.len() + taken.len())
            .into_iter()
            .filter(|cell| !taken.contains(cell))
            .take(members.len())
            .collect();
        taken.extend(cells.iter().copied());

        let points: Vec<Vec2> =
            cells.iter().map(|&cell| grid.cell_center(cell)).collect();
        destinations.extend(assign_destinations(&members, &points));
    }
    destinations
}

/// Pairs units with destinations: each destination, nearest to the target
/// first, takes the closest unit still free. Not the best possible
/// assignment, but it keeps paths from crossing much and is easy to follow.
pub(super) fn assign_destinations<T: Copy>(
    units: &[(T, Vec2)],
    destinations: &[Vec2],
) -> Vec<(T, Vec2)> {
    let mut free: Vec<(T, Vec2)> = units.to_vec();
    let mut pairs = Vec::new();
    for &destination in destinations {
        let Some(closest) = (0..free.len()).min_by(|&a, &b| {
            let distance_a = free[a].1.distance_squared(destination);
            let distance_b = free[b].1.distance_squared(destination);
            distance_a.total_cmp(&distance_b)
        }) else {
            break;
        };
        let (unit, _) = free.swap_remove(closest);
        pairs.push((unit, destination));
    }
    pairs
}
