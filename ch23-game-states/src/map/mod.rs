//! The map: reading the map file built into the program, drawing it, and
//! providing the [`Grid`] resource the rest of the game uses to reason
//! about cells.

pub mod autotile;
pub mod format;
pub mod grid;
mod sprites;

use bevy::prelude::*;

use crate::TILE_SIZE;
use crate::atlas::SpriteAtlas;
use crate::game_state::{GameState, InMatch};
pub use format::{MapData, MapError, Prop, Terrain};
pub use grid::{Grid, MovementLayer};
use sprites::{prop_sprite, terrain_sprite};

/// The map played by the game. `include_str!` reads the file when the
/// program is compiled: its text is part of the executable.
const MAP_TEXT: &str = include_str!("../../assets/maps/crossing.map");

/// Draw order of the map layers. Units will be drawn above them.
const TERRAIN_Z: f32 = 0.0;
/// Props stand on the terrain.
const PROP_Z: f32 = 1.0;

/// Reads the map, draws it and inserts the [`Grid`] resource.
pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        // The text is part of the program, so a mistake in it shows on the
        // first run: stop with the parser's message.
        let map = MapData::parse(MAP_TEXT)
            .unwrap_or_else(|error| panic!("invalid map: {error}"));
        app.insert_resource(map)
            .add_systems(Update, spawn_map.run_if(not(resource_exists::<Grid>)))
            // The map is rebuilt for every match: crystals grow back.
            .add_systems(OnExit(GameState::Match), |mut commands: Commands| {
                commands.remove_resource::<Grid>();
            });
    }
}

/// Marks the entities that draw the terrain of a cell.
#[derive(Component)]
#[require(InMatch = DespawnOnExit(GameState::Match))]
pub struct MapTile;

/// A rock, plant or crystal deposit standing on a cell.
#[derive(Component, Debug)]
#[require(InMatch = DespawnOnExit(GameState::Match))]
pub struct MapProp {
    pub kind: Prop,
    pub cell: UVec2,
}

/// Draws the map and inserts the [`Grid`]. Its run condition runs it
/// whenever there is no `Grid`: on the first frame, and after each match.
fn spawn_map(
    mut commands: Commands,
    map: Res<MapData>,
    atlas: Res<SpriteAtlas>,
) {
    let grid = Grid::from_map(&map);

    for y in 0..map.size.y {
        for x in 0..map.size.x {
            let cell = UVec2::new(x, y);
            let position = grid.cell_center(cell).extend(TERRAIN_Z);
            commands.spawn((
                MapTile,
                atlas.sprite(terrain_sprite(&grid, cell), TILE_SIZE),
                Transform::from_translation(position),
            ));
        }
    }

    for &(cell, kind) in &map.props {
        let position = grid.cell_center(cell).extend(PROP_Z);
        commands.spawn((
            MapProp { kind, cell },
            atlas.sprite(prop_sprite(kind, cell), TILE_SIZE),
            Transform::from_translation(position),
        ));
    }

    info!(
        "map drawn: {} x {} cells, {} props",
        map.size.x,
        map.size.y,
        map.props.len()
    );
    commands.insert_resource(grid);
}
