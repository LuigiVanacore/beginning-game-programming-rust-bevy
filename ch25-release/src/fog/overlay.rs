//! The fog's picture: one image stretched over the map, one pixel per cell,
//! whose alpha follows what the player knows.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat,
};

use super::Fog;
use crate::game_state::{GameState, InMatch};
use crate::map::Grid;

/// Above everything in the world; the interface is drawn on top anyway.
const FOG_Z: f32 = 8.0;
/// The fog's darkness for unexplored and explored cells.
const UNEXPLORED_ALPHA: u8 = 255;
const EXPLORED_ALPHA: u8 = 150;

/// The entity that draws the fog.
#[derive(Component)]
#[require(InMatch = DespawnOnExit(GameState::Match))]
struct FogOverlay;

/// Creates the fog, all unexplored, and the overlay that draws it.
pub(super) fn create_fog(
    mut commands: Commands,
    grid: Res<Grid>,
    mut images: ResMut<Assets<Image>>,
) {
    let size = grid.size();
    let image = images.add(Image::new_fill(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[10, 10, 15, UNEXPLORED_ALPHA],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ));
    commands.spawn((
        FogOverlay,
        Sprite {
            image: image.clone(),
            custom_size: Some(grid.world_size()),
            ..default()
        },
        Transform::from_translation((grid.world_size() / 2.0).extend(FOG_Z)),
    ));
    let cells = (size.x * size.y) as usize;
    commands.insert_resource(Fog {
        size,
        visible: vec![false; cells],
        explored: vec![false; cells],
        image,
    });
}

/// Writes the fog into its image: one pixel per cell, north at the top of
/// the image. Only the alpha changes, written into the image's own pixels.
pub(super) fn paint(fog: &Fog, images: &mut Assets<Image>) {
    let size = fog.size;
    let Some(mut image) = images.get_mut(&fog.image) else {
        return;
    };
    let Some(pixels) = image.data.as_mut() else {
        return;
    };
    let (pixels, _) = pixels.as_chunks_mut::<4>();
    for (index, pixel) in pixels.iter_mut().enumerate() {
        let (x, row) = (index as u32 % size.x, index as u32 / size.x);
        let cell = UVec2::new(x, size.y - 1 - row);
        pixel[3] = if fog.is_visible(cell) {
            0
        } else if fog.is_explored(cell) {
            EXPLORED_ALPHA
        } else {
            UNEXPLORED_ALPHA
        };
    }
}
