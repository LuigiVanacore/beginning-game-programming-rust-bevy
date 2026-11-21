//! Fog of war, for the player's team.
//!
//! A visibility grid with one entry per map cell, recomputed a few times per
//! second from the sight of the player's units and structures. Each cell is
//! unexplored (black), explored (darkened: the ground is known, the enemies
//! are not), or visible. The fog is drawn as one image stretched over the
//! map, one pixel per cell: linear filtering blurs the pixels into soft
//! edges for free.
//!
//! Enemy units are hidden outside visible cells, enemy structures outside
//! explored ones. The computer player doesn't use the fog: it sees the
//! whole map, a simplification worth knowing about.
//!
//! [`vision`] computes what the player sees and hides the rest; [`overlay`]
//! draws the fog.

mod overlay;
mod vision;

use bevy::prelude::*;

use crate::TILE_SIZE;
use crate::game_state::GameState;
use crate::map::Grid;
use crate::structures::MatchStarted;

const UNIT_SIGHT: f32 = 6.0 * TILE_SIZE;
const STRUCTURE_SIGHT: f32 = 5.0 * TILE_SIZE;
const UPDATE_SECONDS: f32 = 0.15;

/// What the player knows about each cell.
#[derive(Resource)]
pub struct Fog {
    size: UVec2,
    visible: Vec<bool>,
    explored: Vec<bool>,
    image: Handle<Image>,
}

impl Fog {
    fn index(&self, cell: UVec2) -> usize {
        (cell.y * self.size.x + cell.x) as usize
    }

    /// Whether the player sees `cell` now.
    pub fn is_visible(&self, cell: UVec2) -> bool {
        self.visible[self.index(cell)]
    }

    /// Whether the player has ever seen `cell`.
    pub fn is_explored(&self, cell: UVec2) -> bool {
        self.explored[self.index(cell)]
    }

    /// Marks the cells within `radius` of `center` as visible and explored.
    fn reveal(&mut self, grid: &Grid, center: Vec2, radius: f32) {
        let min = grid.world_to_cell_clamped(center - radius);
        let max = grid.world_to_cell_clamped(center + radius);
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                let cell = UVec2::new(x, y);
                if grid.cell_center(cell).distance(center) <= radius {
                    let index = self.index(cell);
                    self.visible[index] = true;
                    self.explored[index] = true;
                }
            }
        }
    }
}

/// Fog of war for the player's team.
pub struct FogPlugin;

impl Plugin for FogPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                overlay::create_fog.run_if(not(resource_exists::<Fog>)),
                vision::update_fog,
                vision::hide_effects,
            )
                .chain()
                .run_if(resource_exists::<MatchStarted>),
        )
        .add_systems(
            OnExit(GameState::Match),
            |mut commands: Commands| {
                commands.remove_resource::<Fog>();
            },
        );
    }
}
