//! Units and the components shared by everything that fights: [`team`]s,
//! and health, bodies, armor and weapons ([`combat_stats`]).

mod combat_stats;
mod team;

use bevy::prelude::*;
use serde::Deserialize;

use crate::TILE_SIZE;
use crate::atlas::{SpriteAtlas, UnitSprite};
use crate::economy::Harvester;
use crate::game_state::{GameState, InMatch};
use crate::orders::Order;
use crate::stats::Stats;
pub use combat_stats::{
    Armor, ArmorClass, Body, Health, Locomotion, SupplyCost, Weapon,
    WeaponKind, WeaponStats,
};
pub use team::{PLAYER_TEAM, Team};

/// Units are drawn above the terrain, the props and the structures.
const UNIT_Z: f32 = 2.0;

/// What a unit is. Its stats come from the data file.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[require(
    Transform,
    Visibility,
    Order,
    InMatch = DespawnOnExit(GameState::Match)
)]
pub enum UnitKind {
    Worker,
    Trooper,
    RocketTrooper,
    Scout,
    Tank,
    Hovertank,
}

impl UnitKind {
    /// The name shown to the player.
    pub fn name(self) -> &'static str {
        match self {
            UnitKind::Worker => "Worker",
            UnitKind::Trooper => "Trooper",
            UnitKind::RocketTrooper => "Rocket trooper",
            UnitKind::Scout => "Scout",
            UnitKind::Tank => "Tank",
            UnitKind::Hovertank => "Hovertank",
        }
    }

    /// The sprite of this unit kind (in the sheet's unit rows).
    pub fn sprite(self) -> UnitSprite {
        match self {
            UnitKind::Worker => UnitSprite::Worker,
            UnitKind::Trooper => UnitSprite::Soldier,
            UnitKind::RocketTrooper => UnitSprite::RocketSoldier,
            UnitKind::Scout => UnitSprite::Buggy,
            UnitKind::Tank => UnitSprite::Tank,
            UnitKind::Hovertank => UnitSprite::Hovertank,
        }
    }
}

/// Spawns a unit with everything it needs. Bevy adds the required components
/// (`Transform`, `Visibility`, `Order`) by itself.
///
/// The stats are copied from the data file into components: systems then
/// query `Body` or `Locomotion` and work the same for every kind of unit, and
/// for structures too.
pub fn spawn_unit(
    commands: &mut Commands,
    stats: &Stats,
    atlas: &SpriteAtlas,
    kind: UnitKind,
    team: Team,
    position: Vec2,
) -> Entity {
    let unit_stats = stats.unit(kind);
    let mut sprite = atlas.sprite(kind.sprite().index(team.color()), TILE_SIZE);
    // Every unit sprite faces east; the red team starts in the east, so it
    // faces west, towards the enemy.
    sprite.flip_x = team == Team::Red;

    let mut unit = commands.spawn((
        kind,
        team,
        Health::full(unit_stats.health),
        Body {
            radius: unit_stats.radius,
        },
        Armor(unit_stats.armor),
        Locomotion {
            speed: unit_stats.speed,
            layer: unit_stats.layer,
        },
        SupplyCost(unit_stats.supply),
        sprite,
        Transform::from_translation(position.extend(UNIT_Z)),
    ));
    // Only some units are armed, and only workers harvest: these are
    // components of their own, so the systems that use them never see
    // the other units.
    if let Some(weapon) = unit_stats.weapon {
        unit.insert(Weapon {
            stats: weapon,
            cooldown_left: 0.0,
        });
    }
    if kind == UnitKind::Worker {
        unit.insert(Harvester::default());
    }
    unit.id()
}
