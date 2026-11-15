//! The AI's workers: who they are, harvesting when idle, and training more.

use bevy::prelude::*;

use super::super::Producers;
use super::{Worker, Workers};
use crate::economy::{Deposit, Treasury};
use crate::orders::Order;
use crate::stats::Stats;
use crate::structures::{StructureKind, enqueue};
use crate::units::{Team, UnitKind};

/// The workers of `team`, with their position and order.
pub(super) fn workers_of(workers: &Workers, team: Team) -> Vec<Worker> {
    workers
        .iter()
        .filter(|(_, _, owner, _)| **owner == team)
        .map(|(entity, transform, _, order)| {
            (entity, transform.translation.truncate(), *order)
        })
        .collect()
}

/// Idle workers go to the deposit closest to the base.
pub(super) fn send_idle_to_harvest(
    commands: &mut Commands,
    workers: &[Worker],
    deposits: &Query<(Entity, &Transform), With<Deposit>>,
    home: Vec2,
) {
    let nearest = deposits.iter().min_by(|a, b| {
        let distance_a = a.1.translation.truncate().distance(home);
        let distance_b = b.1.translation.truncate().distance(home);
        distance_a.total_cmp(&distance_b)
    });
    let Some((deposit, _)) = nearest else {
        return;
    };
    for (worker, _, order) in workers {
        if *order == Order::Idle {
            commands.entity(*worker).try_insert(Order::Harvest(deposit));
        }
    }
}

/// Queues a worker in an idle command center of `team`. Without crystals,
/// it tries again next time.
pub(super) fn train_worker(
    producers: &mut Producers,
    team: Team,
    stats: &Stats,
    treasury: &mut Treasury,
) {
    let idle_center = producers.iter_mut().find(|(owner, kind, producer)| {
        **owner == team
            && **kind == StructureKind::CommandCenter
            && producer.queue.is_empty()
    });
    if let Some((_, _, mut producer)) = idle_center {
        let _ = enqueue(
            &mut producer,
            UnitKind::Worker,
            team,
            stats,
            treasury,
            |_| true,
        );
    }
}
