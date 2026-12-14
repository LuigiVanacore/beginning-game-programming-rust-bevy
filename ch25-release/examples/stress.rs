//! A benchmark: 150 units per side attack-move into each other, and the
//! average frame time is logged every few seconds. Used to measure the
//! effect of performance work.
//!
//! cargo run --release --example stress

use bevy::diagnostic::{
    Diagnostic, DiagnosticsStore, FrameTimeDiagnosticsPlugin,
};
use bevy::prelude::*;
use bevy::window::PresentMode;
use dustfall::atlas::SpriteAtlas;
use dustfall::game_state::AutoStart;
use dustfall::map::{Grid, MovementLayer};
use dustfall::movement::plan_route;
use dustfall::orders::Order;
use dustfall::stats::Stats;
use dustfall::structures::MatchStarted;
use dustfall::units::{Team, UnitKind, spawn_unit};
use dustfall::{GamePlugins, TILE_SIZE};

/// Units per side; the `STRESS_UNITS` environment variable overrides it.
const UNITS_PER_SIDE: usize = 150;
const KINDS: [UnitKind; 4] = [
    UnitKind::Trooper,
    UnitKind::RocketTrooper,
    UnitKind::Tank,
    UnitKind::Scout,
];
const MEASURE_SECONDS: f32 = 30.0;
/// How often the frame time is logged.
const REPORT_SECONDS: f32 = 3.0;

#[derive(Resource)]
struct Spawned;

fn main() {
    App::new()
        // Without vsync the frame time measures the work, not the screen's
        // refresh rate.
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                present_mode: PresentMode::AutoNoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_plugins(GamePlugins)
        .insert_resource(AutoStart(true))
        .add_systems(
            Update,
            (
                spawn_armies
                    .run_if(resource_exists::<MatchStarted>)
                    .run_if(not(resource_exists::<Spawned>)),
                report.run_if(resource_exists::<Spawned>),
            ),
        )
        .run();
}

fn spawn_armies(
    mut commands: Commands,
    grid: Res<Grid>,
    stats: Res<Stats>,
    atlas: Res<SpriteAtlas>,
) {
    commands.insert_resource(Spawned);
    let per_side = std::env::var("STRESS_UNITS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(UNITS_PER_SIDE);
    let center = grid.world_size() / 2.0;
    for (team, side) in [(Team::Blue, -1.0), (Team::Red, 1.0)] {
        // Eight tiles from the center, on the diagonal; each side attacks
        // where the other one starts.
        let offset = Vec2::splat(side * 8.0 * TILE_SIZE);
        let army = Army {
            team,
            home: center + offset,
            target: center - offset,
            count: per_side,
        };
        spawn_side(&mut commands, &grid, &stats, &atlas, army);
    }
}

/// One side of the benchmark: who, where, against where, how many.
struct Army {
    team: Team,
    home: Vec2,
    target: Vec2,
    count: usize,
}

/// Spawns one side around its home, attack-moving to the other side.
fn spawn_side(
    commands: &mut Commands,
    grid: &Grid,
    stats: &Stats,
    atlas: &SpriteAtlas,
    army: Army,
) {
    let layer = MovementLayer::Ground;
    let Some(home_cell) = grid
        .world_to_cell(army.home)
        .and_then(|cell| grid.nearest_passable(cell, layer))
    else {
        return;
    };
    // Two units per cell: the separation spreads them out.
    let cells = grid.cells_around(home_cell, layer, army.count / 2);
    for (index, cell) in cells.iter().cycle().take(army.count).enumerate() {
        let kind = KINDS[index % KINDS.len()];
        let position =
            grid.cell_center(*cell) + Vec2::splat((index % 2) as f32 * 10.0);
        let unit =
            spawn_unit(commands, stats, atlas, kind, army.team, position);
        let order = Order::AttackMove {
            destination: army.target,
        };
        commands.entity(unit).insert(order);
        if let Some(path) = plan_route(grid, position, army.target, layer) {
            commands.entity(unit).insert(path);
        }
    }
}

fn report(
    time: Res<Time<Real>>,
    mut since: Local<f32>,
    mut total: Local<f32>,
    diagnostics: Res<DiagnosticsStore>,
    units: Query<(), With<UnitKind>>,
    mut exit: MessageWriter<AppExit>,
) {
    *since += time.delta_secs();
    *total += time.delta_secs();
    if *since < REPORT_SECONDS {
        return;
    }
    *since = 0.0;
    let frame_ms = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FRAME_TIME)
        .and_then(Diagnostic::average)
        .unwrap_or(0.0);
    info!(
        "t={:.0}s units {} frame {frame_ms:.1} ms ({:.0} fps)",
        *total,
        units.iter().count(),
        1000.0 / frame_ms.max(0.001)
    );
    if *total >= MEASURE_SECONDS {
        exit.write(AppExit::Success);
    }
}
