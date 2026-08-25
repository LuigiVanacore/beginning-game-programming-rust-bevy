//! The economy running by itself: the blue workers harvest the nearest
//! crystals and the blue structures train units. Watch the crystals and the
//! supply in the top bar, and the command center in the selection panel.
//!
//! cargo run --example economy

use bevy::prelude::*;
use dustfall::GamePlugins;
use dustfall::economy::{Deposit, Harvester, Treasury};
use dustfall::orders::Order;
use dustfall::selection::Selected;
use dustfall::stats::Stats;
use dustfall::structures::{MatchStarted, Producer, StructureKind};
use dustfall::units::{PLAYER_TEAM, Team, UnitKind};

/// How often the crystals and the workers are logged.
const REPORT_SECONDS: f32 = 5.0;

/// Inserted once the orders are given.
#[derive(Resource)]
struct Started;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Dustfall: economy".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(GamePlugins)
        .add_systems(
            Update,
            (
                send_workers
                    .run_if(resource_exists::<MatchStarted>)
                    .run_if(not(resource_exists::<Started>)),
                keep_producing.run_if(resource_exists::<Started>),
                report.run_if(resource_exists::<Started>),
            ),
        )
        .run();
}

/// Every blue worker harvests the deposit closest to it, and the blue
/// command center is selected, to show the command panel.
fn send_workers(
    mut commands: Commands,
    workers: Query<(Entity, &Transform, &Team, &UnitKind)>,
    deposits: Query<(Entity, &Transform), With<Deposit>>,
    structures: Query<(Entity, &Team, &StructureKind)>,
) {
    if deposits.is_empty() {
        return; // The deposits appear a frame after the stats.
    }
    for (worker, transform, team, kind) in &workers {
        if *team != PLAYER_TEAM || *kind != UnitKind::Worker {
            continue;
        }
        let position = transform.translation.truncate();
        let nearest = deposits.iter().min_by(|a, b| {
            let distance_a = a.1.translation.truncate().distance(position);
            let distance_b = b.1.translation.truncate().distance(position);
            distance_a.total_cmp(&distance_b)
        });
        if let Some((deposit, _)) = nearest {
            commands.entity(worker).insert(Order::Harvest(deposit));
        }
    }
    for (structure, team, kind) in &structures {
        if *team == PLAYER_TEAM && *kind == StructureKind::CommandCenter {
            commands.entity(structure).insert(Selected);
        }
    }
    commands.insert_resource(Started);
}

/// Keeps one unit in every blue queue, like an eager player: workers at the
/// command center, troopers at the barracks.
fn keep_producing(
    stats: Res<Stats>,
    mut treasury: ResMut<Treasury>,
    mut producers: Query<(&StructureKind, &Team, &mut Producer)>,
) {
    for (kind, team, mut producer) in &mut producers {
        if *team != PLAYER_TEAM || !producer.queue.is_empty() {
            continue;
        }
        let unit = match kind {
            StructureKind::CommandCenter => UnitKind::Worker,
            StructureKind::Barracks => UnitKind::Trooper,
            _ => continue,
        };
        if treasury.spend(*team, stats.unit(unit).cost) {
            producer.queue.push_back(unit);
        }
    }
}

/// Every `REPORT_SECONDS`, logs the crystals and what each worker is doing.
fn report(
    time: Res<Time>,
    mut timer: Local<Option<Timer>>,
    treasury: Res<Treasury>,
    workers: Query<(&Harvester, &Order, &Team)>,
) {
    let timer = timer.get_or_insert_with(|| {
        Timer::from_seconds(REPORT_SECONDS, TimerMode::Repeating)
    });
    if !timer.tick(time.delta()).just_finished() {
        return;
    }
    let steps: Vec<String> = workers
        .iter()
        .filter(|(_, _, team)| **team == PLAYER_TEAM)
        .map(|(harvester, order, _)| match order {
            Order::Harvest(_) => {
                format!("{:?}+{}", harvester.step, harvester.carrying)
            }
            other => format!("{other:?}"),
        })
        .collect();
    info!(
        "crystals {}: workers {steps:?}",
        treasury.crystals(PLAYER_TEAM)
    );
}
