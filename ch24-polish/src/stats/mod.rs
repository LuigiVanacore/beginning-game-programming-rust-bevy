//! Game data: costs, health, speeds, weapons and the rules of the economy,
//! loaded from `assets/data/game.stats.ron`.
//!
//! Balancing a strategy game means changing these numbers over and over: in
//! a data file they change without recompiling.

mod loader;

use std::collections::HashMap;

use bevy::prelude::*;
use serde::Deserialize;

use crate::map::MovementLayer;
use crate::structures::StructureKind;
use crate::units::{ArmorClass, UnitKind, WeaponStats};
use loader::{StatsLoader, insert_stats, start_loading_stats};

/// All the game data. Once loaded it is copied into a resource, so systems
/// read it with `Res<Stats>`.
#[derive(Asset, Resource, TypePath, Deserialize, Debug, Clone)]
pub struct Stats {
    units: HashMap<UnitKind, UnitStats>,
    structures: HashMap<StructureKind, StructureStats>,
    pub economy: EconomyStats,
}

impl Stats {
    /// The stats of a unit kind. Every kind has stats in the data
    /// file.
    pub fn unit(&self, kind: UnitKind) -> &UnitStats {
        &self.units[&kind]
    }

    /// The stats of a structure kind. Every kind has stats in the data
    /// file.
    pub fn structure(&self, kind: StructureKind) -> &StructureStats {
        &self.structures[&kind]
    }

    /// Reads the stats from the text of a RON file.
    pub fn parse(text: &str) -> Result<Stats, ron::error::SpannedError> {
        ron::from_str(text)
    }
}

/// The numbers of one unit kind.
#[derive(Deserialize, Debug, Clone)]
pub struct UnitStats {
    pub cost: u32,
    pub supply: u32,
    pub build_time: f32,
    pub health: u32,
    pub armor: ArmorClass,
    pub radius: f32,
    pub speed: f32,
    pub layer: MovementLayer,
    pub weapon: Option<WeaponStats>,
    /// A structure the team must own before it can train this unit.
    #[serde(default)]
    pub requires: Option<StructureKind>,
    /// The structures this unit can build.
    #[serde(default)]
    pub builds: Vec<StructureKind>,
}

/// The numbers of one structure kind.
#[derive(Deserialize, Debug, Clone)]
pub struct StructureStats {
    pub cost: u32,
    pub build_time: f32,
    pub health: u32,
    /// How much the structure raises its team's supply limit.
    pub supply: u32,
    /// The units it trains, in the order of the production hotkeys.
    pub produces: Vec<UnitKind>,
    /// Turrets have a gun. #[serde(default)] lets the data file leave
    /// it out for every other structure.
    #[serde(default)]
    pub weapon: Option<WeaponStats>,
}

/// The rules of the economy.
#[derive(Deserialize, Debug, Clone)]
pub struct EconomyStats {
    pub starting_crystals: u32,
    pub max_supply: u32,
    pub gather_time: f32,
    pub cargo: u32,
    pub rich_cargo: u32,
    pub deposit_crystals: u32,
    pub rich_deposit_crystals: u32,
    pub max_queue: usize,
}

/// Loads the game data.
pub struct StatsPlugin;

impl Plugin for StatsPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<Stats>()
            .init_asset_loader::<StatsLoader>()
            .add_systems(Startup, start_loading_stats)
            .add_systems(
                Update,
                insert_stats.run_if(not(resource_exists::<Stats>)),
            );
    }
}
