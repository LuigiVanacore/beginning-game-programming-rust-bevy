//! The pixels of the minimap, and how each layer is painted on them: the
//! terrain under the fog, the crystals, the structures, the units and the
//! outline of the view.

use bevy::prelude::*;

use super::CELL_PIXELS;
use crate::TILE_SIZE;
use crate::fog::Fog;
use crate::map::{Grid, Terrain};
use crate::structures::Footprint;
use crate::units::{PLAYER_TEAM, Team};

const BLACK: [u8; 4] = [0, 0, 0, 255];
const CRYSTAL_COLOR: [u8; 4] = [120, 240, 255, 255];
const VIEW_COLOR: [u8; 4] = [255, 255, 255, 255];

fn terrain_color(terrain: Terrain) -> [u8; 4] {
    match terrain {
        Terrain::Ground => [150, 80, 55, 255],
        Terrain::Forest => [95, 55, 120, 255],
        Terrain::MushroomForest => [120, 65, 140, 255],
        Terrain::Canal | Terrain::Ice => [160, 200, 215, 255],
    }
}

fn team_color(team: Team) -> [u8; 4] {
    match team {
        Team::Blue => [60, 140, 255, 255],
        Team::Red => [255, 70, 60, 255],
    }
}

/// What the player may know about the map: everything without fog;
/// otherwise enemy structures once explored, enemy units only in sight.
pub struct Knowledge<'a> {
    pub grid: &'a Grid,
    pub fog: Option<&'a Fog>,
}

impl Knowledge<'_> {
    fn shows(&self, position: Vec2, team: Team, structure: bool) -> bool {
        let (Some(fog), Some(cell)) =
            (self.fog, self.grid.world_to_cell(position))
        else {
            return true;
        };
        team == PLAYER_TEAM
            || (structure && fog.is_explored(cell))
            || (!structure && fog.is_visible(cell))
    }

    fn explored(&self, cell: UVec2) -> bool {
        self.fog.is_none_or(|fog| fog.is_explored(cell))
    }
}

/// The pixels of the minimap, with `y` pointing down like in every image.
pub struct Canvas {
    pub pixels: Vec<u8>,
    pub size: UVec2,
}

impl Canvas {
    fn put(&mut self, x: i32, y: i32, color: [u8; 4]) {
        if x < 0 || y < 0 || x >= self.size.x as i32 || y >= self.size.y as i32
        {
            return;
        }
        let index = (y as usize * self.size.x as usize + x as usize) * 4;
        self.pixels[index..index + 4].copy_from_slice(&color);
    }

    /// The pixel of a world position: north is at the top of the image.
    fn pixel(&self, world: Vec2) -> IVec2 {
        let per_unit = CELL_PIXELS as f32 / TILE_SIZE;
        IVec2::new(
            (world.x * per_unit) as i32,
            self.size.y as i32 - 1 - (world.y * per_unit) as i32,
        )
    }

    fn fill(&mut self, min: IVec2, max: IVec2, color: [u8; 4]) {
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                self.put(x, y, color);
            }
        }
    }

    /// The terrain: black where unexplored, darker where out of sight.
    pub fn terrain(&mut self, knowledge: &Knowledge) {
        for py in 0..self.size.y {
            for px in 0..self.size.x {
                // Image rows go down, map rows go up.
                let cell = UVec2::new(
                    px / CELL_PIXELS,
                    (self.size.y - 1 - py) / CELL_PIXELS,
                );
                let color = fogged_color(knowledge, cell);
                self.put(px as i32, py as i32, color);
            }
        }
    }

    /// A small square on every crystal deposit someone has seen.
    pub fn deposits(
        &mut self,
        knowledge: &Knowledge,
        cells: impl Iterator<Item = UVec2>,
    ) {
        for cell in cells.filter(|cell| knowledge.explored(*cell)) {
            let center = self.pixel(knowledge.grid.cell_center(cell));
            self.fill(center - 1, center + 1, CRYSTAL_COLOR);
        }
    }

    /// The footprints of the structures the player knows about.
    pub fn structures<'a>(
        &mut self,
        knowledge: &Knowledge,
        structures: impl Iterator<Item = (&'a Footprint, &'a Team)>,
    ) {
        for (footprint, team) in structures {
            if !knowledge.shows(footprint.center(), *team, true) {
                continue;
            }
            let corner_a = self.pixel(footprint.anchor.as_vec2() * TILE_SIZE);
            let far = (footprint.anchor + footprint.size).as_vec2() * TILE_SIZE;
            let corner_b = self.pixel(far - 1.0);
            self.fill(
                corner_a.min(corner_b),
                corner_a.max(corner_b),
                team_color(*team),
            );
        }
    }

    /// A dot for every unit the player can see.
    pub fn units(
        &mut self,
        knowledge: &Knowledge,
        units: impl Iterator<Item = (Vec2, Team)>,
    ) {
        for (position, team) in units {
            if knowledge.shows(position, team, false) {
                let pixel = self.pixel(position);
                self.fill(pixel, pixel + 1, team_color(team));
            }
        }
    }

    /// The outline of a world rectangle.
    pub fn outline(&mut self, world: Rect) {
        // `max` lies just past the view, like `far` in `structures`.
        let top_left = self.pixel(Vec2::new(world.min.x, world.max.y - 1.0));
        let bottom_right =
            self.pixel(Vec2::new(world.max.x - 1.0, world.min.y));
        for x in top_left.x..=bottom_right.x {
            self.put(x, top_left.y, VIEW_COLOR);
            self.put(x, bottom_right.y, VIEW_COLOR);
        }
        for y in top_left.y..=bottom_right.y {
            self.put(top_left.x, y, VIEW_COLOR);
            self.put(bottom_right.x, y, VIEW_COLOR);
        }
    }
}

/// The color of a cell under the fog.
fn fogged_color(knowledge: &Knowledge, cell: UVec2) -> [u8; 4] {
    let color = terrain_color(knowledge.grid.terrain(cell));
    match knowledge.fog {
        Some(fog) if !fog.is_explored(cell) => BLACK,
        Some(fog) if !fog.is_visible(cell) => {
            let mut darker = color.map(|channel| channel / 2);
            darker[3] = 255;
            darker
        }
        _ => color,
    }
}
