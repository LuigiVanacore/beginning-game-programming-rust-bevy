//! The components shared by everything that fights, units and structures
//! alike: bodies, armor, health and weapons.

use bevy::prelude::*;
use serde::Deserialize;

use crate::map::MovementLayer;

/// What a weapon fires: it decides the damage against each armor class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum WeaponKind {
    Bullet,
    Rocket,
    Shell,
    Plasma,
}

/// How something is protected.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum ArmorClass {
    Infantry,
    LightVehicle,
    HeavyVehicle,
    Structure,
}

/// A weapon: how far it reaches, how hard it hits, and how often.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct WeaponStats {
    /// How far the weapon reaches, from the shooter's center to the edge of
    /// the target, in world units.
    pub range: f32,
    /// Damage of one shot before the armor multiplier.
    pub damage: f32,
    /// Seconds between two shots.
    pub cooldown: f32,
    pub kind: WeaponKind,
}

/// The circle an entity occupies on the ground: used to click on it, to
/// draw its selection ring and to measure weapon ranges.
#[derive(Component, Clone, Copy, Debug)]
pub struct Body {
    pub radius: f32,
}

/// The armor of a unit or structure.
#[derive(Component, Clone, Copy, Debug)]
pub struct Armor(pub ArmorClass);

/// How a unit moves. Structures don't have it.
#[derive(Component, Clone, Copy, Debug)]
pub struct Locomotion {
    /// Top speed, in world units per second.
    pub speed: f32,
    pub layer: MovementLayer,
}

/// How much of the supply limit a unit takes.
#[derive(Component, Clone, Copy, Debug)]
pub struct SupplyCost(pub u32);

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

/// An armed entity's weapon, and the time until it can fire again.
#[derive(Component, Debug)]
pub struct Weapon {
    pub stats: WeaponStats,
    pub cooldown_left: f32,
}
