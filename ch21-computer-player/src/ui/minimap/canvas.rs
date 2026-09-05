//! The pixels of the minimap, and how each layer is painted on them: the
//! terrain, the crystals, the structures, the units and the
//! outline of the view.

use bevy::prelude::*;

use super::CELL_PIXELS;
use crate::TILE_SIZE;
use crate::map::{Grid, Terrain};
use crate::structures::Footprint;
use crate::units::Team;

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

    /// The terrain.
    pub fn terrain(&mut self, grid: &Grid) {
        for py in 0..self.size.y {
            for px in 0..self.size.x {
                // Image rows go down, map rows go up.
                let cell = UVec2::new(
                    px / CELL_PIXELS,
                    (self.size.y - 1 - py) / CELL_PIXELS,
                );
                let color = terrain_color(grid.terrain(cell));
                self.put(px as i32, py as i32, color);
            }
        }
    }

    /// A small square on every crystal deposit.
    pub fn deposits(
        &mut self,
        grid: &Grid,
        cells: impl Iterator<Item = UVec2>,
    ) {
        for cell in cells {
            let center = self.pixel(grid.cell_center(cell));
            self.fill(center - 1, center + 1, CRYSTAL_COLOR);
        }
    }

    /// The footprints of the structures.
    pub fn structures<'a>(
        &mut self,
        structures: impl Iterator<Item = (&'a Footprint, &'a Team)>,
    ) {
        for (footprint, team) in structures {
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

    /// A dot for every unit.
    pub fn units(&mut self, units: impl Iterator<Item = (Vec2, Team)>) {
        for (position, team) in units {
            let pixel = self.pixel(position);
            self.fill(pixel, pixel + 1, team_color(team));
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
