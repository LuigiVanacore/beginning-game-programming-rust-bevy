//! The chapter 5 showcase: the main structures, every unit in every team color,
//! and the props of the map. Run it with `cargo run --example showcase`.

use bevy::prelude::*;
use dustfall::TILE_SIZE;
use dustfall::atlas::{
    AtlasPlugin, PropSprite, SpriteAtlas, StructureSprite, TeamColor,
    TerrainSprite, UnitSprite,
};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Dustfall".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(AtlasPlugin)
        .add_systems(Startup, (spawn_camera, spawn_showcase))
        .add_systems(Update, look_around)
        .run();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((Camera2d, Msaa::Off));
}

/// Draw order: the ground at the back, then props and units, then labels.
const GROUND_Z: f32 = 0.0;
const OBJECT_Z: f32 = 1.0;
const LABEL_Z: f32 = 2.0;

fn spawn_showcase(mut commands: Commands, atlas: Res<SpriteAtlas>) {
    spawn_ground(&mut commands, &atlas);
    spawn_structures(&mut commands, &atlas);
    spawn_units(&mut commands, &atlas);
    spawn_props(&mut commands, &atlas);
}

/// Covers the window with ground tiles, alternating the two plain variants.
fn spawn_ground(commands: &mut Commands, atlas: &SpriteAtlas) {
    let (columns, rows) = (21, 12);
    for row in 0..rows {
        for column in 0..columns {
            let tile = if (row + column) % 3 == 0 {
                TerrainSprite::GroundAlt
            } else {
                TerrainSprite::Ground
            };
            let x = (column as f32 - (columns - 1) as f32 / 2.0) * TILE_SIZE;
            let y = (row as f32 - (rows - 1) as f32 / 2.0) * TILE_SIZE;
            commands.spawn((
                atlas.sprite(tile.index(), TILE_SIZE),
                Transform::from_xyz(x, y, GROUND_Z),
            ));
        }
    }
}

/// The structures the player will build, each two tiles wide, with its name.
fn spawn_structures(commands: &mut Commands, atlas: &SpriteAtlas) {
    let structures = [
        (StructureSprite::CommandCenter, "Command Center"),
        (StructureSprite::Barracks, "Barracks"),
        (StructureSprite::Hangar, "Factory"),
        (StructureSprite::Generator, "Generator"),
        (StructureSprite::Dome, "Laboratory"),
        (StructureSprite::Turret, "Turret"),
        (StructureSprite::Radar, "Radar"),
    ];
    let size = 2.0 * TILE_SIZE;
    let spacing = size + 24.0;
    let left = -(structures.len() as f32 - 1.0) * spacing / 2.0;
    let y = 220.0;

    for (i, (structure, name)) in structures.into_iter().enumerate() {
        let x = left + i as f32 * spacing;
        commands.spawn((
            atlas.sprite(structure.index(), size),
            Transform::from_xyz(x, y, OBJECT_Z),
        ));
        commands.spawn((
            Text2d::new(name),
            TextFont {
                font_size: FontSize::Px(16.0),
                ..default()
            },
            Transform::from_xyz(x, y - size / 2.0 - 14.0, LABEL_Z),
        ));
    }
}

/// Makes a unit turn left and right from time to time, to show that a single
/// sprite (facing right) is enough for both directions.
#[derive(Component)]
struct LookAround(Timer);

/// One row of units for every team color.
fn spawn_units(commands: &mut Commands, atlas: &SpriteAtlas) {
    let spacing = TILE_SIZE + 8.0;
    let left = -(UnitSprite::ALL.len() as f32 - 1.0) * spacing / 2.0;
    let top = 40.0;

    for (row, color) in TeamColor::ALL.into_iter().enumerate() {
        let y = top - row as f32 * TILE_SIZE;
        for (column, unit) in UnitSprite::ALL.into_iter().enumerate() {
            // Give every unit a slightly different period, so they don't all
            // turn at the same moment.
            let period = 1.0 + 0.13 * ((row * 7 + column * 3) % 10) as f32;
            commands.spawn((
                atlas.sprite(unit.index(color), TILE_SIZE),
                Transform::from_xyz(
                    left + column as f32 * spacing,
                    y,
                    OBJECT_Z,
                ),
                LookAround(Timer::from_seconds(period, TimerMode::Repeating)),
            ));
        }
    }
}

/// Rocks, plants and crystal deposits along the bottom of the window.
fn spawn_props(commands: &mut Commands, atlas: &SpriteAtlas) {
    let props = [
        PropSprite::RedCrystalsRich,
        PropSprite::RedCrystals,
        PropSprite::RedBoulders,
        PropSprite::TallTree,
        PropSprite::BigMushroom,
        PropSprite::CactusCluster,
        PropSprite::Shrub,
        PropSprite::BlueBoulders,
        PropSprite::BlueCrystals,
        PropSprite::BlueCrystalsRich,
    ];
    let spacing = TILE_SIZE + 16.0;
    let left = -(props.len() as f32 - 1.0) * spacing / 2.0;
    let y = -280.0;

    for (i, prop) in props.into_iter().enumerate() {
        commands.spawn((
            atlas.sprite(prop.index(), TILE_SIZE),
            Transform::from_xyz(left + i as f32 * spacing, y, OBJECT_Z),
        ));
    }
}

fn look_around(
    time: Res<Time>,
    mut units: Query<(&mut LookAround, &mut Sprite)>,
) {
    for (mut look, mut sprite) in &mut units {
        look.0.tick(time.delta());
        if look.0.just_finished() {
            sprite.flip_x = !sprite.flip_x;
        }
    }
}
