//! The grid: the map seen as a matrix of cells, used to convert between
//! world positions and cells and to answer "can a unit stand here?".

use std::collections::{HashSet, VecDeque};

use bevy::prelude::*;

use super::format::{MapData, Terrain};
use crate::TILE_SIZE;

/// How a unit moves, which decides the cells it can enter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Deserialize)]
pub enum MovementLayer {
    /// Infantry and wheeled or tracked vehicles: ground only.
    Ground,
    /// Hovering vehicles: ground, canals and ice.
    Hover,
}

/// The cells of the current map. The south-west corner of the map is at the
/// world origin, so cell `(x, y)` covers the square from
/// `(x, y) * TILE_SIZE` to `(x + 1, y + 1) * TILE_SIZE`.
#[derive(Resource, Debug)]
pub struct Grid {
    size: UVec2,
    terrain: Vec<Terrain>,
    /// Cells occupied by something solid, such as rocks and crystals.
    blocked: Vec<bool>,
}

impl Grid {
    /// Builds the grid of a parsed map: its terrain, with the props as
    /// blocked cells.
    pub fn from_map(map: &MapData) -> Grid {
        let cell_count = (map.size.x * map.size.y) as usize;
        let mut grid = Grid {
            size: map.size,
            terrain: Vec::with_capacity(cell_count),
            blocked: vec![false; cell_count],
        };
        for y in 0..map.size.y {
            for x in 0..map.size.x {
                grid.terrain.push(map.terrain(UVec2::new(x, y)));
            }
        }
        for &(cell, _) in &map.props {
            grid.set_blocked(cell, true);
        }
        grid
    }

    /// Size of the map, in cells.
    pub fn size(&self) -> UVec2 {
        self.size
    }

    /// Size of the map, in world units.
    pub fn world_size(&self) -> Vec2 {
        self.size.as_vec2() * TILE_SIZE
    }

    /// Converts a position that may lie outside the map into a cell.
    pub fn cell(&self, position: IVec2) -> Option<UVec2> {
        let inside = position.x >= 0
            && position.y >= 0
            && (position.x as u32) < self.size.x
            && (position.y as u32) < self.size.y;
        inside.then(|| position.as_uvec2())
    }

    /// The world position of the center of `cell`.
    pub fn cell_center(&self, cell: UVec2) -> Vec2 {
        (cell.as_vec2() + 0.5) * TILE_SIZE
    }

    /// The cell containing a world position, if it is on the map.
    pub fn world_to_cell(&self, position: Vec2) -> Option<UVec2> {
        self.cell((position / TILE_SIZE).floor().as_ivec2())
    }

    /// The cell containing a world position, or the closest cell of the map
    /// if the position is outside it.
    pub fn world_to_cell_clamped(&self, position: Vec2) -> UVec2 {
        (position / TILE_SIZE)
            .floor()
            .as_ivec2()
            .clamp(IVec2::ZERO, self.size.as_ivec2() - 1)
            .as_uvec2()
    }

    /// The terrain of `cell`.
    pub fn terrain(&self, cell: UVec2) -> Terrain {
        self.terrain[self.index(cell)]
    }

    /// Whether something stands on `cell`: a prop or a structure.
    pub fn is_blocked(&self, cell: UVec2) -> bool {
        self.blocked[self.index(cell)]
    }

    /// Marks `cell` as blocked or free, when a structure is placed or
    /// destroyed.
    pub fn set_blocked(&mut self, cell: UVec2, blocked: bool) {
        let index = self.index(cell);
        self.blocked[index] = blocked;
    }

    /// Whether a unit moving on `layer` can enter `cell`.
    pub fn is_passable(&self, cell: UVec2, layer: MovementLayer) -> bool {
        if self.is_blocked(cell) {
            return false;
        }
        match self.terrain(cell) {
            Terrain::Ground => true,
            Terrain::Canal | Terrain::Ice => layer == MovementLayer::Hover,
            Terrain::Forest | Terrain::MushroomForest => false,
        }
    }

    /// The `count` cells closest to `start` that a unit on `layer` can stand
    /// on and walk to, nearest first. A breadth-first search: it visits the
    /// cells in rings of growing distance and never crosses an obstacle, so
    /// no unit ends up walled in behind a forest. Empty if `start` itself is
    /// not passable.
    pub fn cells_around(
        &self,
        start: UVec2,
        layer: MovementLayer,
        count: usize,
    ) -> Vec<UVec2> {
        let mut found = Vec::new();
        let mut visited = HashSet::from([start]);
        let mut queue = VecDeque::from([start]);

        while let Some(cell) = queue.pop_front() {
            if !self.is_passable(cell, layer) {
                continue;
            }
            found.push(cell);
            if found.len() == count {
                break;
            }
            for next in self.orthogonal_neighbors(cell) {
                if visited.insert(next) {
                    queue.push_back(next);
                }
            }
        }
        found
    }

    /// The passable cell closest to `target`, which may be `target` itself.
    /// This search crosses obstacles: it answers "where can I go that is
    /// near the forest I clicked on?".
    pub fn nearest_passable(
        &self,
        target: UVec2,
        layer: MovementLayer,
    ) -> Option<UVec2> {
        let mut visited = HashSet::from([target]);
        let mut queue = VecDeque::from([target]);
        while let Some(cell) = queue.pop_front() {
            if self.is_passable(cell, layer) {
                return Some(cell);
            }
            for next in self.orthogonal_neighbors(cell) {
                if visited.insert(next) {
                    queue.push_back(next);
                }
            }
        }
        None
    }

    /// The up to four cells sharing an edge with `cell`.
    fn orthogonal_neighbors(
        &self,
        cell: UVec2,
    ) -> impl Iterator<Item = UVec2> + '_ {
        [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y]
            .into_iter()
            .filter_map(move |offset| self.cell(cell.as_ivec2() + offset))
    }

    fn index(&self, cell: UVec2) -> usize {
        assert!(
            cell.x < self.size.x && cell.y < self.size.y,
            "{cell} is outside the map"
        );
        (cell.y * self.size.x + cell.x) as usize
    }
}
