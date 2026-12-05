//! Separation: overlapping units slide apart a little every frame, so that
//! groups don't merge into a single blob.

use bevy::prelude::*;

use crate::map::Grid;
use crate::spatial::SpatialHash;
use crate::units::{Body, Locomotion};

/// How fast overlapping units slide apart, in world units per second.
const SEPARATION_SPEED: f32 = 60.0;

/// Pushes apart units that overlap, a little every frame, so that groups
/// don't merge into a single blob. A push that would move a unit onto a cell
/// it can't stand on is skipped.
///
/// Neighbors come from a spatial hash, so the cost grows with the number of
/// units, not with its square.
pub(super) fn separate_units(
    time: Res<Time>,
    grid: Res<Grid>,
    mut units: Query<(&mut Transform, &Body, &Locomotion)>,
) {
    let bodies: Vec<(Vec2, f32)> = units
        .iter()
        .map(|(transform, body, _)| {
            (transform.translation.truncate(), body.radius)
        })
        .collect();
    let pushes =
        separation_pushes(&bodies, SEPARATION_SPEED * time.delta_secs());

    for ((mut transform, _, locomotion), push) in units.iter_mut().zip(pushes) {
        if push == Vec2::ZERO {
            continue;
        }
        let pushed = transform.translation.truncate() + push;
        let allowed = grid
            .world_to_cell(pushed)
            .is_some_and(|cell| grid.is_passable(cell, locomotion.layer));
        if allowed {
            transform.translation = pushed.extend(transform.translation.z);
        }
    }
}

/// For each body `(position, radius)`, how far to move it this frame to
/// reduce its overlaps with the others. Each push is at most `max_step`.
///
/// A spatial hash finds the neighbors of each body: only bodies in nearby
/// buckets can overlap it, so the others are never looked at.
pub(super) fn separation_pushes(
    bodies: &[(Vec2, f32)],
    max_step: f32,
) -> Vec<Vec2> {
    let mut pushes = vec![Vec2::ZERO; bodies.len()];
    let largest = bodies.iter().map(|(_, radius)| *radius).fold(0.0, f32::max);
    let hash = SpatialHash::new(
        2.0 * largest.max(1.0),
        bodies.iter().map(|(position, _)| *position),
    );
    for a in 0..bodies.len() {
        // Each pair once: only neighbors with a higher index.
        for b in hash
            .near(bodies[a].0, bodies[a].1 + largest)
            .filter(|&b| b > a)
        {
            let (position_a, radius_a) = bodies[a];
            let (position_b, radius_b) = bodies[b];
            let offset = position_a - position_b;
            let overlap = radius_a + radius_b - offset.length();
            if overlap <= 0.0 {
                continue;
            }
            // Two units on the exact same spot have no direction to move
            // apart: pick one that depends on their order.
            let direction =
                offset.try_normalize().unwrap_or(Vec2::from_angle(a as f32));
            pushes[a] += direction * overlap / 2.0;
            pushes[b] -= direction * overlap / 2.0;
        }
    }
    for push in &mut pushes {
        *push = push.clamp_length_max(max_step);
    }
    pushes
}
