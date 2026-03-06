//! What every fighting unit carries: health, and a weapon if it is armed.

use bevy::prelude::*;

/// What a weapon fires: it decides the damage against each armor class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponKind {
    Bullet,
    Rocket,
    Shell,
    Plasma,
}

/// How a unit is protected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmorClass {
    Infantry,
    LightVehicle,
    HeavyVehicle,
}

/// A weapon: how far it reaches, how hard it hits, and how often.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponStats {
    /// How far the weapon reaches, from the unit's center to the edge of
    /// the target, in world units.
    pub range: f32,
    /// Damage of one shot before the armor multiplier.
    pub damage: f32,
    /// Seconds between two shots.
    pub cooldown: f32,
    pub kind: WeaponKind,
}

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

    /// How much health is left, from 0 to 1.
    pub fn fraction(&self) -> f32 {
        self.current as f32 / self.max as f32
    }
}

/// An armed unit's weapon, and the time until it can fire again.
#[derive(Component, Debug)]
pub struct Weapon {
    pub stats: WeaponStats,
    pub cooldown_left: f32,
}
