//! A battle without the player: two groups meet at the center of the map
//! with attack-move orders. Useful to watch and tune combat. Until chapter 11
//! gives the weapons something to fire, the units stop once in range.
//!
//! cargo run --example battle

use bevy::prelude::*;
use dustfall::TILE_SIZE;
use dustfall::atlas::{AtlasPlugin, SpriteAtlas};
use dustfall::camera::{CameraPlugin, CameraSystems, RtsCamera};
use dustfall::combat::CombatPlugin;
use dustfall::map::{Grid, MapPlugin, MovementLayer};
use dustfall::movement::{MovementPlugin, plan_route};
use dustfall::orders::{Order, OrdersPlugin};
use dustfall::selection::SelectionPlugin;
use dustfall::units::{Team, UnitKind, UnitsPlugin, spawn_unit};

/// Each side of the battle.
const ARMY: [(UnitKind, usize); 5] = [
    (UnitKind::Trooper, 5),
    (UnitKind::RocketTrooper, 3),
    (UnitKind::Scout, 2),
    (UnitKind::Tank, 2),
    (UnitKind::Hovertank, 1),
];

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
        .add_plugins((
            AtlasPlugin,
            MapPlugin,
            CameraPlugin,
            UnitsPlugin,
            SelectionPlugin,
            OrdersPlugin,
            MovementPlugin,
            CombatPlugin,
        ))
        .add_systems(
            Update,
            start_battle
                .run_if(resource_added::<Grid>)
                .after(CameraSystems),
        )
        .run();
}

fn start_battle(
    mut commands: Commands,
    grid: Res<Grid>,
    atlas: Res<SpriteAtlas>,
    mut camera: Single<&mut Transform, With<RtsCamera>>,
) {
    let center = grid.world_size() / 2.0;
    camera.translation = center.extend(camera.translation.z);

    let unit_count = ARMY.iter().map(|(_, count)| count).sum();
    for (team, side) in [(Team::Blue, -1.0), (Team::Red, 1.0)] {
        // Six tiles west or east of the center; each army attacks towards
        // the place where the other one starts.
        let offset = Vec2::new(side * 6.0 * TILE_SIZE, 0.0);
        let (home, enemy_home) = (center + offset, center - offset);
        let Some(home_cell) = grid.world_to_cell(home).and_then(|cell| {
            grid.nearest_passable(cell, MovementLayer::Ground)
        }) else {
            continue;
        };
        let cells =
            grid.cells_around(home_cell, MovementLayer::Ground, unit_count);
        let kinds = ARMY
            .iter()
            .flat_map(|&(kind, count)| std::iter::repeat_n(kind, count));

        for (kind, cell) in kinds.zip(cells) {
            let position = grid.cell_center(cell);
            let unit = spawn_unit(&mut commands, kind, team, position, &atlas);
            let order = Order::AttackMove {
                destination: enemy_home,
            };
            commands.entity(unit).insert(order);
            if let Some(path) =
                plan_route(&grid, position, enemy_home, kind.movement_layer())
            {
                commands.entity(unit).insert(path);
            }
        }
    }
}
