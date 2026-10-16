//! A* pathfinding on the map grid, and path smoothing ([`smoothing`]).
//!
//! Units move in eight directions. Costs are integers: 10 for a straight
//! step and 14 for a diagonal one (about 10 times the square root of 2), so
//! the search never compares floating point numbers.

mod smoothing;

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use bevy::prelude::*;

use crate::map::{Grid, MovementLayer};
pub use smoothing::{line_of_sight, smooth_path};

const STRAIGHT_COST: u32 = 10;
const DIAGONAL_COST: u32 = 14;

/// The eight neighbors of a cell, as offsets.
const NEIGHBORS: [IVec2; 8] = [
    IVec2::new(1, 0),
    IVec2::new(-1, 0),
    IVec2::new(0, 1),
    IVec2::new(0, -1),
    IVec2::new(1, 1),
    IVec2::new(1, -1),
    IVec2::new(-1, 1),
    IVec2::new(-1, -1),
];

/// The cheapest path from `start` to `goal` for a unit on `layer`, both ends
/// included, or `None` if `goal` can't be reached. The start cell doesn't
/// need to be passable: a unit pushed onto an obstacle can still walk away.
pub fn find_path(
    grid: &Grid,
    start: UVec2,
    goal: UVec2,
    layer: MovementLayer,
) -> Option<Vec<UVec2>> {
    if !grid.is_passable(goal, layer) {
        return None;
    }
    let mut search = Search::new(grid, start, goal);
    while let Some(Reverse((estimate, x, y))) = search.open.pop() {
        let cell = UVec2::new(x, y);
        if cell == goal {
            return Some(search.path_to(goal));
        }
        // A stale entry, pushed before a cheaper path to the cell was found:
        // the cell has already been explored from that cheaper path.
        if estimate > search.cost_of(cell) + heuristic(cell, goal) {
            continue;
        }
        search.explore(grid, cell, layer);
    }
    None
}

/// The state of an A* search towards `goal`.
struct Search {
    goal: UVec2,
    width: u32,
    /// The cheapest known cost from the start to each cell.
    cost: Vec<u32>,
    /// The cell we came from along that cheapest path.
    came_from: Vec<Option<UVec2>>,
    /// The cells to explore, cheapest estimated total first. `BinaryHeap`
    /// is a max-heap: `Reverse` turns it into a min-heap.
    open: BinaryHeap<Reverse<(u32, u32, u32)>>,
}

impl Search {
    /// A search that starts from `start`, the only cell known so far.
    fn new(grid: &Grid, start: UVec2, goal: UVec2) -> Self {
        let cell_count = (grid.size().x * grid.size().y) as usize;
        let mut search = Search {
            goal,
            width: grid.size().x,
            cost: vec![u32::MAX; cell_count],
            came_from: vec![None; cell_count],
            open: BinaryHeap::new(),
        };
        search.reach(start, 0, None);
        search
    }

    fn index(&self, cell: UVec2) -> usize {
        (cell.y * self.width + cell.x) as usize
    }

    fn cost_of(&self, cell: UVec2) -> u32 {
        self.cost[self.index(cell)]
    }

    /// Records that `cell` can be reached for `cost`, coming from `from`,
    /// and queues it for exploration.
    fn reach(&mut self, cell: UVec2, cost: u32, from: Option<UVec2>) {
        let index = self.index(cell);
        self.cost[index] = cost;
        self.came_from[index] = from;
        let estimate = cost + heuristic(cell, self.goal);
        self.open.push(Reverse((estimate, cell.x, cell.y)));
    }

    /// Tries every step out of `cell`, keeping the ones that reach a
    /// neighbor more cheaply than any path found so far.
    fn explore(&mut self, grid: &Grid, cell: UVec2, layer: MovementLayer) {
        let cell_cost = self.cost_of(cell);
        for offset in NEIGHBORS {
            let Some(next) = grid.cell(cell.as_ivec2() + offset) else {
                continue;
            };
            if !can_step(grid, cell, offset, layer) {
                continue;
            }
            let next_cost = cell_cost + step_cost(offset);
            if next_cost < self.cost_of(next) {
                self.reach(next, next_cost, Some(cell));
            }
        }
    }

    /// Walks the `came_from` links back from `goal` to the start.
    fn path_to(&self, goal: UVec2) -> Vec<UVec2> {
        let mut path = vec![goal];
        let mut current = goal;
        while let Some(previous) = self.came_from[self.index(current)] {
            path.push(previous);
            current = previous;
        }
        path.reverse();
        path
    }
}

/// The cost of one step by `offset`.
fn step_cost(offset: IVec2) -> u32 {
    if offset.x != 0 && offset.y != 0 {
        DIAGONAL_COST
    } else {
        STRAIGHT_COST
    }
}

/// Whether a unit can step from `cell` by `offset`. A diagonal step also
/// needs both cells it squeezes between to be free: no cutting corners
/// through the edge of a forest.
fn can_step(
    grid: &Grid,
    cell: UVec2,
    offset: IVec2,
    layer: MovementLayer,
) -> bool {
    let passable = |offset: IVec2| {
        grid.cell(cell.as_ivec2() + offset)
            .is_some_and(|cell| grid.is_passable(cell, layer))
    };
    if !passable(offset) {
        return false;
    }
    if offset.x != 0 && offset.y != 0 {
        passable(IVec2::new(offset.x, 0)) && passable(IVec2::new(0, offset.y))
    } else {
        true
    }
}

/// The cost of the best path from `from` to `to` if there were no obstacles
/// ("octile distance"): diagonal steps while both coordinates differ, then
/// straight ones. It never overestimates, so A* finds the cheapest path.
fn heuristic(from: UVec2, to: UVec2) -> u32 {
    let distance = (from.as_ivec2() - to.as_ivec2()).abs().as_uvec2();
    let diagonal = distance.min_element();
    let straight = distance.max_element() - diagonal;
    diagonal * DIAGONAL_COST + straight * STRAIGHT_COST
}
