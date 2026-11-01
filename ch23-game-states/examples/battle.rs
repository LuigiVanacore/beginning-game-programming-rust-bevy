//! A battle without the player: two groups meet at the center of the map
//! with attack-move orders, near a red turret. Useful to watch and tune combat.
//!
//! cargo run --example battle

use bevy::prelude::*;
use dustfall::atlas::SpriteAtlas;
use dustfall::camera::{CameraSystems, RtsCamera};
use dustfall::game_state::AutoStart;
use dustfall::map::{Grid, MovementLayer};
use dustfall::movement::plan_route;
use dustfall::orders::Order;
use dustfall::stats::Stats;
use dustfall::structures::{
    MatchStarted, StructureKind, find_site, spawn_structure,
};
use dustfall::units::{Team, UnitKind, spawn_unit};
use dustfall::{GamePlugins, TILE_SIZE};

/// Each side of the battle.
const ARMY: [(UnitKind, usize); 5] = [
    (UnitKind::Trooper, 5),
    (UnitKind::RocketTrooper, 3),
    (UnitKind::Scout, 2),
    (UnitKind::Tank, 2),
    (UnitKind::Hovertank, 1),
];

/// Inserted once the battle has started.
#[derive(Resource)]
struct BattleStarted;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Dustfall: battle".into(),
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
            start_battle
                .run_if(resource_exists::<MatchStarted>)
                .run_if(not(resource_exists::<BattleStarted>))
                .after(CameraSystems),
        )
        .run();
}

fn start_battle(
    mut commands: Commands,
    mut grid: ResMut<Grid>,
    stats: Res<Stats>,
    atlas: Res<SpriteAtlas>,
    mut camera: Single<&mut Transform, With<RtsCamera>>,
) {
    commands.insert_resource(BattleStarted);
    let center = grid.world_size() / 2.0;
    camera.translation = center.extend(camera.translation.z);

    // A red turret at the ford, to see turrets fight.
    let ford = center + Vec2::new(2.0 * TILE_SIZE, 0.0);
    spawn_turret(&mut commands, &mut grid, &stats, &atlas, ford);

    for (team, side) in [(Team::Blue, -1.0), (Team::Red, 1.0)] {
        // Six tiles west or east of the center; each army attacks towards
        // the place where the other one starts.
        let offset = Vec2::new(side * 6.0 * TILE_SIZE, 0.0);
        let (home, enemy_home) = (center + offset, center - offset);
        spawn_army(
            &mut commands,
            &grid,
            &stats,
            &atlas,
            team,
            home,
            enemy_home,
        );
    }
}

/// A red turret on the nearest free cell to `position`.
fn spawn_turret(
    commands: &mut Commands,
    grid: &mut Grid,
    stats: &Stats,
    atlas: &SpriteAtlas,
    position: Vec2,
) {
    let Some(anchor) = grid
        .world_to_cell(position)
        .and_then(|cell| find_site(grid, cell, UVec2::ONE))
    else {
        return;
    };
    let turret = StructureKind::Turret;
    spawn_structure(commands, grid, stats, atlas, turret, Team::Red, anchor);
}

/// One side's [`ARMY`] around `home`, attack-moving to `target`.
fn spawn_army(
    commands: &mut Commands,
    grid: &Grid,
    stats: &Stats,
    atlas: &SpriteAtlas,
    team: Team,
    home: Vec2,
    target: Vec2,
) {
    let Some(home_cell) = grid
        .world_to_cell(home)
        .and_then(|cell| grid.nearest_passable(cell, MovementLayer::Ground))
    else {
        return;
    };
    let unit_count = ARMY.iter().map(|(_, count)| count).sum();
    let cells = grid.cells_around(home_cell, MovementLayer::Ground, unit_count);
    let kinds = ARMY
        .iter()
        .flat_map(|&(kind, count)| std::iter::repeat_n(kind, count));

    for (kind, cell) in kinds.zip(cells) {
        let position = grid.cell_center(cell);
        let unit = spawn_unit(commands, stats, atlas, kind, team, position);
        let order = Order::AttackMove {
            destination: target,
        };
        commands.entity(unit).insert(order);
        let layer = stats.unit(kind).layer;
        if let Some(path) = plan_route(grid, position, target, layer) {
            commands.entity(unit).insert(path);
        }
    }
}
