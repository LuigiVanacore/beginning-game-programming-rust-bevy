//! The sprite atlas: loading the sprite sheet once, and naming the sprites it
//! contains so the rest of the game never deals with raw indices.
//!
//! All the art comes from Kenney's "RTS Pack: Sci-Fi". The file
//! `assets/Tilesheet/scifi_tilesheet@2.png` is a grid of 18 x 7 cells of
//! 128 x 128 pixels. The index of a cell is `row * ATLAS_COLUMNS + column`:
//!
//! ```text
//!               columns 0..=5   columns 6..=13   columns 14..=17
//! rows 0..=2    terrain and canals ............  structures
//! rows 3..=6    props           units, one row per team color .....
//! ```
//!
//! Units exist in four colors. Every color uses the same columns, one row
//! below the other (blue, red, green, gray), so the sprite of a unit in a
//! given color is found by moving down a few rows.

mod sprites;

use bevy::prelude::*;

pub use sprites::{
    PropSprite, StructureSprite, TeamColor, TerrainSprite, UnitSprite,
};

/// Size of one cell of the sprite sheet, in pixels.
pub const ATLAS_CELL_PIXELS: u32 = 128;
/// Number of cells in a row of the sprite sheet.
pub const ATLAS_COLUMNS: u32 = 18;
/// Number of rows of the sprite sheet.
pub const ATLAS_ROWS: u32 = 7;

/// Path of the sprite sheet, relative to the `assets` folder.
const ATLAS_PATH: &str = "Tilesheet/scifi_tilesheet@2.png";

/// Row of the blue units: the first of the four unit rows.
const FIRST_UNIT_ROW: u32 = 3;

/// Converts a (column, row) position in the sheet into an atlas index.
pub const fn atlas_index(column: u32, row: u32) -> usize {
    (row * ATLAS_COLUMNS + column) as usize
}

/// The loaded sprite sheet: the image and the grid layout that cuts it into
/// cells. Stored as a resource so every system can build sprites from it.
#[derive(Resource)]
pub struct SpriteAtlas {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
}

impl SpriteAtlas {
    /// Creates a [`Sprite`] showing the cell at `index`, drawn `size` world
    /// units wide and tall.
    pub fn sprite(&self, index: usize, size: f32) -> Sprite {
        Sprite {
            custom_size: Some(Vec2::splat(size)),
            ..Sprite::from_atlas_image(
                self.image.clone(),
                TextureAtlas {
                    layout: self.layout.clone(),
                    index,
                },
            )
        }
    }
}

/// The rectangle of the cell at `index` in the sheet, in texture coordinates
/// (0 to 1, `y` pointing down), inset like the sprites' cells. Custom shaders
/// that draw a single cell of the sheet need it.
pub fn cell_uv_rect(index: usize) -> Rect {
    let sheet_size = UVec2::new(ATLAS_COLUMNS, ATLAS_ROWS) * ATLAS_CELL_PIXELS;
    let column = index as u32 % ATLAS_COLUMNS;
    let row = index as u32 / ATLAS_COLUMNS;
    let corner = UVec2::new(column, row) * ATLAS_CELL_PIXELS;
    let min = (corner + CELL_INSET_PIXELS).as_vec2() / sheet_size.as_vec2();
    let max = (corner + ATLAS_CELL_PIXELS - CELL_INSET_PIXELS).as_vec2()
        / sheet_size.as_vec2();
    Rect::from_corners(min, max)
}

/// How many pixels we leave out on each side of a cell.
///
/// The GPU samples textures with linear filtering: a pixel drawn at the very
/// edge of a sprite is a blend of the last texel of the cell and the first
/// texel of the cell next to it. On map tiles this shows up as thin lines
/// between tiles. Sampling each cell from one pixel inside its border keeps
/// the blend within the cell, and losing 1 pixel out of 128 is invisible.
const CELL_INSET_PIXELS: u32 = 1;

/// Builds the layout that cuts the sheet into cells, each slightly inset.
///
/// `TextureAtlasLayout::from_grid` would do the cutting for us, but it can't
/// shrink the cells, so we add the rectangles one by one in index order.
fn inset_grid_layout() -> TextureAtlasLayout {
    let sheet_size = UVec2::new(ATLAS_COLUMNS, ATLAS_ROWS) * ATLAS_CELL_PIXELS;
    let mut layout = TextureAtlasLayout::new_empty(sheet_size);
    for row in 0..ATLAS_ROWS {
        for column in 0..ATLAS_COLUMNS {
            let corner = UVec2::new(column, row) * ATLAS_CELL_PIXELS;
            let min = corner + UVec2::splat(CELL_INSET_PIXELS);
            let max =
                corner + UVec2::splat(ATLAS_CELL_PIXELS - CELL_INSET_PIXELS);
            layout.add_texture(URect::from_corners(min, max));
        }
    }
    layout
}

impl FromWorld for SpriteAtlas {
    fn from_world(world: &mut World) -> Self {
        let image = world.resource::<AssetServer>().load(ATLAS_PATH);
        let layout = world
            .resource_mut::<Assets<TextureAtlasLayout>>()
            .add(inset_grid_layout());
        SpriteAtlas { image, layout }
    }
}

/// Loads the sprite sheet and makes it available as the [`SpriteAtlas`]
/// resource.
pub struct AtlasPlugin;

impl Plugin for AtlasPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpriteAtlas>();
    }
}
