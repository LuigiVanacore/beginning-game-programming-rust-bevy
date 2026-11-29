//! The harvesting state machine: to the deposit, gathering, back to the
//! nearest command center, and again.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::{
    DEPOSIT_RADIUS, Deposit, HarvestStep, Harvester, SEARCH_RADIUS, Treasury,
};
use crate::map::{Grid, MovementLayer};
use crate::movement::{Path, WORK_REACH, walk_within};
use crate::orders::Order;
use crate::stats::Stats;
use crate::structures::{StructureKind, UnderConstruction};
use crate::units::{Body, Locomotion, Team};

type Deposits<'w, 's> =
    Query<'w, 's, (Entity, &'static Transform, &'static mut Deposit)>;

type DropOffs<'w, 's> = Query<
    'w,
    's,
    (
        &'static Transform,
        &'static Team,
        &'static StructureKind,
        &'static Body,
    ),
    Without<UnderConstruction>,
>;

type Workers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Transform,
        &'static Team,
        &'static Locomotion,
        &'static mut Order,
        &'static mut Harvester,
        Option<&'static Path>,
    ),
>;

/// One worker on its trip: who walks, along which path, for which team.
struct Trip<'a> {
    walker: (Entity, Vec2, MovementLayer),
    path: Option<&'a Path>,
    team: Team,
}

/// The world the harvesting workers move in: Bevy fills every field, as if
/// each were a parameter of the system.
#[derive(SystemParam)]
pub(super) struct HarvestWorld<'w, 's> {
    commands: Commands<'w, 's>,
    time: Res<'w, Time>,
    grid: Res<'w, Grid>,
    stats: Res<'w, Stats>,
    treasury: ResMut<'w, Treasury>,
    deposits: Deposits<'w, 's>,
    drop_offs: DropOffs<'w, 's>,
}

/// Moves every harvesting worker one step along its trip.
pub(super) fn harvest(mut world: HarvestWorld, mut workers: Workers) {
    for (worker, transform, team, locomotion, mut order, mut harvester, path) in
        &mut workers
    {
        let Order::Harvest(deposit) = *order else {
            continue;
        };
        let trip = Trip {
            walker: (
                worker,
                transform.translation.truncate(),
                locomotion.layer,
            ),
            path,
            team: *team,
        };
        match harvester.step {
            HarvestStep::ToDeposit => {
                let new_order =
                    world.walk_to_deposit(&trip, deposit, &mut harvester);
                if let Some(new_order) = new_order {
                    *order = new_order;
                }
            }
            HarvestStep::Gathering { elapsed } => {
                world.gather(deposit, &mut harvester, elapsed);
            }
            HarvestStep::ToDropOff => {
                world.walk_to_drop_off(&trip, &mut harvester);
            }
        }
    }
}

impl HarvestWorld<'_, '_> {
    /// Walks toward `deposit`; within reach, starts gathering. If the
    /// deposit is gone, returns the new order: the nearest deposit around
    /// it, or idle.
    fn walk_to_deposit(
        &mut self,
        trip: &Trip,
        deposit: Entity,
        harvester: &mut Harvester,
    ) -> Option<Order> {
        let Ok((_, transform, _)) = self.deposits.get(deposit) else {
            let around = harvester.last_deposit.unwrap_or(trip.walker.1);
            return Some(match nearest_deposit(&self.deposits, around) {
                Some(other) => Order::Harvest(other),
                None => Order::Idle,
            });
        };
        let target = transform.translation.truncate();
        harvester.last_deposit = Some(target);
        if self.walk(trip, (target, DEPOSIT_RADIUS)) {
            harvester.step = HarvestStep::Gathering { elapsed: 0.0 };
        }
        None
    }

    /// One frame of gathering: a full load takes `gather_time`, then the
    /// worker heads for a drop-off. The deposit disappears when it is empty.
    fn gather(
        &mut self,
        deposit: Entity,
        harvester: &mut Harvester,
        elapsed: f32,
    ) {
        let elapsed = elapsed + self.time.delta_secs();
        let Ok((entity, _, mut deposit)) = self.deposits.get_mut(deposit)
        else {
            harvester.step = HarvestStep::ToDeposit;
            return;
        };
        // Emptied by another worker this frame: look for another.
        if deposit.crystals == 0 {
            harvester.step = HarvestStep::ToDeposit;
            return;
        }
        if elapsed < self.stats.economy.gather_time {
            harvester.step = HarvestStep::Gathering { elapsed };
            return;
        }
        let taken = deposit.cargo.min(deposit.crystals);
        deposit.crystals -= taken;
        harvester.carrying += taken;
        if deposit.crystals == 0 {
            self.commands.entity(entity).despawn();
        }
        harvester.step = HarvestStep::ToDropOff;
    }

    /// Walks toward the nearest command center; within reach, unloads the
    /// crystals into the treasury and heads back to the deposit.
    fn walk_to_drop_off(&mut self, trip: &Trip, harvester: &mut Harvester) {
        let position = trip.walker.1;
        let Some(target) =
            nearest_drop_off(&self.drop_offs, trip.team, position)
        else {
            return; // No command center: wait.
        };
        if self.walk(trip, target) {
            self.treasury.add(trip.team, harvester.carrying);
            harvester.carrying = 0;
            harvester.step = HarvestStep::ToDeposit;
        }
    }

    /// One step of the walk toward `target` (position, radius): true once
    /// the worker is within reach.
    fn walk(&mut self, trip: &Trip, target: (Vec2, f32)) -> bool {
        walk_within(
            &mut self.commands,
            &self.grid,
            trip.walker,
            trip.path,
            target,
            WORK_REACH,
        )
    }
}

/// The deposit closest to `position`, within [`SEARCH_RADIUS`].
fn nearest_deposit(deposits: &Deposits, position: Vec2) -> Option<Entity> {
    deposits
        .iter()
        .map(|(entity, transform, _)| {
            (entity, transform.translation.truncate().distance(position))
        })
        .filter(|&(_, distance)| distance <= SEARCH_RADIUS)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(entity, _)| entity)
}

/// The nearest finished command center of `team`, as (position, radius).
fn nearest_drop_off(
    structures: &DropOffs,
    team: Team,
    position: Vec2,
) -> Option<(Vec2, f32)> {
    structures
        .iter()
        .filter(|(_, owner, kind, _)| {
            **owner == team && **kind == StructureKind::CommandCenter
        })
        .map(|(transform, _, _, body)| {
            (transform.translation.truncate(), body.radius)
        })
        .min_by(|a, b| {
            a.0.distance_squared(position)
                .total_cmp(&b.0.distance_squared(position))
        })
}
