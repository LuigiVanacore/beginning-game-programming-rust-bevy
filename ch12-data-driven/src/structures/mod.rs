//! Structures: the bases each team starts with.
//!
//! A structure covers 2 x 2 cells, which become impassable. Chapter 15 makes
//! some of them train new units.

mod bases;
mod kind;
mod placement;

use bevy::prelude::*;

use crate::map::Grid;
use crate::stats::Stats;

pub use kind::{Footprint, StructureKind};
pub use placement::{
    find_site, search_outwards, site_is_free, spawn_structure,
};

/// Structures are drawn above the props and below the units.
pub const STRUCTURE_Z: f32 = 1.5;

/// Inserted once the starting bases exist, so they are spawned only once.
#[derive(Resource)]
pub struct MatchStarted;

/// Structures and the starting bases.
pub struct StructuresPlugin;

impl Plugin for StructuresPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(placement::free_footprint).add_systems(
            Update,
            bases::spawn_bases
                .run_if(resource_exists::<Grid>)
                .run_if(resource_exists::<Stats>)
                .run_if(not(resource_exists::<MatchStarted>)),
        );
    }
}
