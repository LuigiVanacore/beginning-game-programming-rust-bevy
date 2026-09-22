//! Moving a group: each unit gets its own destination around the target.

use bevy::prelude::*;

use super::Order;
use crate::map::{Grid, MovementLayer};
use crate::movement::{Path, group_destinations, plan_route};

/// Sends `units` (id, position, layer) towards `target`, spread around it,
/// and gives each one `order`.
pub fn send_group(
    commands: &mut Commands,
    grid: &Grid,
    units: &[(Entity, Vec2, MovementLayer)],
    target: Vec2,
    order: Order,
) {
    for (unit, destination) in group_destinations(grid, units, target) {
        let (_, position, layer) = units
            .iter()
            .find(|(entity, ..)| *entity == unit)
            .expect("group_destinations only returns the units it was given");
        // An attack-move keeps the unit's own destination, so the group
        // stays spread out when it resumes walking after a fight.
        let order = match order {
            Order::AttackMove { .. } => Order::AttackMove { destination },
            other => other,
        };
        // `try_` variants: a unit may die on the same frame it gets an order.
        let mut entity = commands.entity(unit);
        entity.try_insert(order);
        match plan_route(grid, *position, destination, *layer) {
            Some(path) => entity.try_insert(path),
            None => entity.try_remove::<Path>(),
        };
    }
}
