//! What every unit carries to fight: its health. Weapons come in chapter
//! 10.

use bevy::prelude::*;

/// Health points: the entity dies when `current` reaches zero.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Health {
    pub current: u32,
    pub max: u32,
}

impl Health {
    /// Full health, `max` points.
    pub fn full(max: u32) -> Health {
        Health { current: max, max }
    }
}
