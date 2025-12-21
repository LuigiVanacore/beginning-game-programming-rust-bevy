//! The ground: a square field of tiles, centered on the origin.

use bevy::prelude::*;

/// Size of one map tile in world units (one unit is one screen pixel).
const TILE_SIZE: f32 = 64.0;
/// The field is a square of this many tiles per side.
const FIELD_TILES: u32 = 32;

/// The pictures, relative to the `assets` folder. Each one is a PNG file of
/// 64 x 64 pixels.
const GROUND_PATH: &str = "PNG/Default size/Tile/scifiTile_42.png";
const MUSHROOMS_PATH: &str = "PNG/Default size/Tile/scifiTile_28.png";

/// Draw order: higher `z` is drawn on top. The ground is at the back.
pub const GROUND_Z: f32 = 0.0;

/// Covers a square field, centered on the origin, with ground tiles.
pub fn spawn_ground(mut commands: Commands, asset_server: Res<AssetServer>) {
    let ground: Handle<Image> = asset_server.load(GROUND_PATH);
    let mushrooms: Handle<Image> = asset_server.load(MUSHROOMS_PATH);
    let half = (FIELD_TILES - 1) as f32 / 2.0;
    for row in 0..FIELD_TILES {
        for column in 0..FIELD_TILES {
            let x = (column as f32 - half) * TILE_SIZE;
            let y = (row as f32 - half) * TILE_SIZE;
            // A cheap formula that scatters mushrooms over about one tile in
            // seven, so the ground does not look like one repeated picture.
            let image = if (row * row + column * 3) % 7 == 0 {
                mushrooms.clone()
            } else {
                ground.clone()
            };
            commands.spawn((
                Sprite::from_image(image),
                Transform::from_xyz(x, y, GROUND_Z),
            ));
        }
    }
}
