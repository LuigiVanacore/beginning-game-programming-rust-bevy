//! Structures: the bases each team starts with, and the production of new
//! units.
//!
//! A structure covers 2 x 2 cells, which become impassable. With a structure
//! selected, Q, W and E train the first, second and third unit it offers,
//! and a right click sets the rally point where new units go.

mod bases;
mod kind;
mod placement;
mod production;
mod training;

use std::collections::VecDeque;

use bevy::prelude::*;

use crate::map::Grid;
use crate::movement::MovementSystems;
use crate::orders::OrderSystems;
use crate::stats::Stats;
use crate::units::UnitKind;

pub use kind::{Footprint, StructureKind};
pub use placement::{
    find_site, search_outwards, site_is_free, spawn_structure,
};

/// Structures are drawn above the props and below the units.
pub const STRUCTURE_Z: f32 = 1.5;

/// A structure that trains units, one at a time, from a queue.
#[derive(Component, Debug, Default)]
pub struct Producer {
    pub queue: VecDeque<UnitKind>,
    /// Seconds spent on the unit at the front of the queue.
    pub progress: f32,
    /// Whether the front unit has started: it then holds its supply.
    pub started: bool,
    /// Where new units go.
    pub rally: Option<Vec2>,
}

impl Producer {
    /// The front unit starts again from nothing, and frees its supply.
    pub fn restart(&mut self) {
        self.progress = 0.0;
        self.started = false;
    }
}

/// Inserted once the starting bases exist, so they are spawned only once.
#[derive(Resource)]
pub struct MatchStarted;

/// Structures and the production of units.
pub struct StructuresPlugin;

impl Plugin for StructuresPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(placement::free_footprint)
            .add_systems(
                Update,
                bases::spawn_bases
                    .run_if(resource_exists::<Grid>)
                    .run_if(resource_exists::<Stats>)
                    .run_if(not(resource_exists::<MatchStarted>)),
            )
            .add_systems(
                Update,
                (training::queue_units, training::set_rally_points)
                    .in_set(OrderSystems)
                    .run_if(resource_exists::<MatchStarted>),
            )
            .add_systems(
                Update,
                production::advance_production
                    .after(MovementSystems)
                    .run_if(resource_exists::<MatchStarted>),
            )
            .add_systems(
                Update,
                (
                    production::draw_production_progress,
                    production::draw_rally_points,
                ),
            );
    }
}
