//! The economy running by itself: the blue workers harvest the nearest
//! crystals, one of them builds a lab, and the blue structures train units.
//! Watch the crystals and the supply at the top of the window.
//!
//! cargo run --example economy

use bevy::prelude::*;
use dustfall::GamePlugins;
use dustfall::atlas::SpriteAtlas;
use dustfall::construction::start_construction;
use dustfall::economy::{Deposit, Harvester, Treasury};
use dustfall::game_state::AutoStart;
use dustfall::map::Grid;
use dustfall::orders::Order;
use dustfall::selection::Selected;
use dustfall::stats::Stats;
use dustfall::structures::{
    Footprint, MatchStarted, Producer, StructureKind, UnderConstruction,
    find_site,
};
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
        // Straight into a match, no menu.
        .insert_resource(AutoStart(true))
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

/// Every blue worker but the first harvests the deposit closest to it; the
/// first one builds a lab next to the command center, which is selected to
/// show the command panel.
fn send_workers(
    mut commands: Commands,
    mut grid: ResMut<Grid>,
    stats: Res<Stats>,
    atlas: Res<SpriteAtlas>,
    workers: Query<(Entity, &Transform, &Team, &UnitKind)>,
    deposits: Query<(Entity, &Transform), With<Deposit>>,
    structures: Query<(Entity, &Team, &StructureKind, &Footprint)>,
) {
    if deposits.is_empty() {
        return; // The deposits appear a frame after the stats.
    }
    let mut blue_workers = workers
        .iter()
        .filter(|(.., team, kind)| {
            **team == PLAYER_TEAM && **kind == UnitKind::Worker
        })
        .map(|(worker, transform, ..)| {
            (worker, transform.translation.truncate())
        });
    let builder = blue_workers.next();
    for (worker, position) in blue_workers {
        if let Some(deposit) = nearest_deposit(&deposits, position) {
            commands.entity(worker).insert(Order::Harvest(deposit));
        }
    }
    for (structure, team, kind, footprint) in &structures {
        if *team != PLAYER_TEAM || *kind != StructureKind::CommandCenter {
            continue;
        }
        commands.entity(structure).insert(Selected);
        if let Some((worker, _)) = builder {
            build_lab(
                &mut commands,
                &mut grid,
                &stats,
                &atlas,
                footprint,
                worker,
            );
        }
    }
    commands.insert_resource(Started);
}

/// The deposit closest to `position`.
fn nearest_deposit(
    deposits: &Query<(Entity, &Transform), With<Deposit>>,
    position: Vec2,
) -> Option<Entity> {
    deposits
        .iter()
        .min_by(|a, b| {
            let distance_a = a.1.translation.truncate().distance(position);
            let distance_b = b.1.translation.truncate().distance(position);
            distance_a.total_cmp(&distance_b)
        })
        .map(|(deposit, _)| deposit)
}

/// `worker` builds a lab three cells north of the command center at
/// `base`, or on the closest free spot to it.
fn build_lab(
    commands: &mut Commands,
    grid: &mut Grid,
    stats: &Stats,
    atlas: &SpriteAtlas,
    base: &Footprint,
    worker: Entity,
) {
    let near = base.anchor + UVec2::new(0, 3);
    let Some(anchor) = find_site(grid, near, UVec2::splat(2)) else {
        return;
    };
    let lab = StructureKind::Lab;
    let site = start_construction(
        commands,
        grid,
        stats,
        atlas,
        lab,
        PLAYER_TEAM,
        anchor,
    );
    commands.entity(worker).insert(Order::Build(site));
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
    sites: Query<(&StructureKind, &UnderConstruction)>,
    labs: Query<&StructureKind, Without<UnderConstruction>>,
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
    let building: Vec<String> = sites
        .iter()
        .map(|(kind, site)| format!("{kind:?} {:.0}s", site.progress))
        .collect();
    let labs = labs
        .iter()
        .filter(|kind| **kind == StructureKind::Lab)
        .count();
    info!(
        "crystals {}: workers {steps:?}, building {building:?}, \
         finished labs {labs}",
        treasury.crystals(PLAYER_TEAM)
    );
}
