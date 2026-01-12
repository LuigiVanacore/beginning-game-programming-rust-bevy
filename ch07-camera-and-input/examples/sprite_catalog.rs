//! A development tool: shows every cell of the sprite sheet with its atlas
//! index underneath, so we can look up the index of any sprite.
//!
//! Run it with `cargo run --example sprite_catalog`.

use bevy::prelude::*;
use dustfall::atlas::{
    ATLAS_COLUMNS, ATLAS_ROWS, AtlasPlugin, SpriteAtlas, atlas_index,
};

/// Size of a cell on screen, in pixels.
const CELL_SIZE: f32 = 60.0;
/// Distance between two cells on screen, in pixels.
const CELL_STEP_X: f32 = 68.0;
const CELL_STEP_Y: f32 = 84.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Dustfall - sprite catalog".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.15, 0.15, 0.18)))
        .add_plugins(AtlasPlugin)
        .add_systems(Startup, spawn_catalog)
        .run();
}

fn spawn_catalog(mut commands: Commands, atlas: Res<SpriteAtlas>) {
    commands.spawn((Camera2d, Msaa::Off));

    let left = -(ATLAS_COLUMNS as f32 - 1.0) * CELL_STEP_X / 2.0;
    let top = (ATLAS_ROWS as f32 - 1.0) * CELL_STEP_Y / 2.0;

    for row in 0..ATLAS_ROWS {
        for column in 0..ATLAS_COLUMNS {
            let index = atlas_index(column, row);
            let position = Vec3::new(
                left + column as f32 * CELL_STEP_X,
                top - row as f32 * CELL_STEP_Y + 8.0,
                0.0,
            );

            commands.spawn((
                atlas.sprite(index, CELL_SIZE),
                Transform::from_translation(position),
            ));
            commands.spawn((
                Text2d::new(index.to_string()),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                Transform::from_translation(
                    position - Vec3::Y * (CELL_SIZE / 2.0 + 9.0),
                ),
            ));
        }
    }
}
