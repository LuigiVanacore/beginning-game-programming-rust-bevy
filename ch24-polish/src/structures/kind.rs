//! What a structure is: its kind and the cells it stands on.

use bevy::prelude::*;
use serde::Deserialize;

use crate::TILE_SIZE;
use crate::atlas::StructureSprite;
use crate::game_state::{GameState, InMatch};

/// Most structures cover this many cells.
pub(super) const FOOTPRINT_SIZE: UVec2 = UVec2::splat(2);

/// The kinds of structures.
#[derive(
    Component,
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Deserialize,
)]
#[require(Transform, Visibility, InMatch = DespawnOnExit(GameState::Match))]
pub enum StructureKind {
    CommandCenter,
    Barracks,
    Factory,
    Generator,
    Turret,
    Lab,
}

impl StructureKind {
    /// Every structure kind.
    pub const ALL: [StructureKind; 6] = [
        StructureKind::CommandCenter,
        StructureKind::Barracks,
        StructureKind::Factory,
        StructureKind::Generator,
        StructureKind::Turret,
        StructureKind::Lab,
    ];

    /// The cells it covers.
    pub fn size(self) -> UVec2 {
        match self {
            StructureKind::Turret => UVec2::ONE,
            _ => FOOTPRINT_SIZE,
        }
    }

    /// The name shown to the player.
    pub fn name(self) -> &'static str {
        match self {
            StructureKind::CommandCenter => "Command center",
            StructureKind::Barracks => "Barracks",
            StructureKind::Factory => "Factory",
            StructureKind::Generator => "Generator",
            StructureKind::Turret => "Turret",
            StructureKind::Lab => "Lab",
        }
    }

    /// The sprite that draws this structure.
    pub fn sprite(self) -> StructureSprite {
        match self {
            StructureKind::CommandCenter => StructureSprite::CommandCenter,
            StructureKind::Barracks => StructureSprite::Barracks,
            StructureKind::Factory => StructureSprite::Hangar,
            StructureKind::Generator => StructureSprite::Generator,
            StructureKind::Turret => StructureSprite::Turret,
            StructureKind::Lab => StructureSprite::Dome,
        }
    }
}

/// The cells a structure stands on: `size` cells from `anchor`, its
/// south-west corner.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Footprint {
    pub anchor: UVec2,
    pub size: UVec2,
}

impl Footprint {
    /// The footprint of a structure of `kind` on `anchor`.
    pub fn of(kind: StructureKind, anchor: UVec2) -> Self {
        Footprint {
            anchor,
            size: kind.size(),
        }
    }

    /// The cells the footprint covers.
    pub fn cells(self) -> impl Iterator<Item = UVec2> {
        (0..self.size.y).flat_map(move |y| {
            (0..self.size.x).map(move |x| self.anchor + UVec2::new(x, y))
        })
    }

    /// The world position of the center of the footprint.
    pub fn center(self) -> Vec2 {
        (self.anchor.as_vec2() + self.size.as_vec2() / 2.0) * TILE_SIZE
    }
}
