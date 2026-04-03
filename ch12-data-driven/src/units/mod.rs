//! Units: the components every unit carries and the starting armies. The
//! [`team`]s, and health and weapons ([`combat_stats`]), live in their own
//! modules.

mod combat_stats;
mod team;

use bevy::prelude::*;

use crate::TILE_SIZE;
use crate::atlas::{SpriteAtlas, UnitSprite};
use crate::map::{Grid, MapData, MovementLayer};
use crate::orders::Order;
pub use combat_stats::{ArmorClass, Health, Weapon, WeaponKind, WeaponStats};
pub use team::{PLAYER_TEAM, Team};

/// Units are drawn above the terrain and the props.
const UNIT_Z: f32 = 2.0;

/// What a unit is. Its stats derive from it.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[require(Transform, Visibility, Order)]
pub enum UnitKind {
    Worker,
    Trooper,
    RocketTrooper,
    Scout,
    Tank,
    Hovertank,
}

impl UnitKind {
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

    pub fn movement_layer(self) -> MovementLayer {
        match self {
            UnitKind::Hovertank => MovementLayer::Hover,
            _ => MovementLayer::Ground,
        }
    }

    /// The size of the unit on the ground, in world units: used to click on
    /// it and to draw its selection ring.
    pub fn radius(self) -> f32 {
        match self {
            UnitKind::Worker | UnitKind::Trooper | UnitKind::RocketTrooper => {
                16.0
            }
            UnitKind::Scout => 22.0,
            UnitKind::Tank | UnitKind::Hovertank => 26.0,
        }
    }

    /// Top speed, in world units per second (a tile is 64).
    pub fn speed(self) -> f32 {
        match self {
            UnitKind::Worker => 90.0,
            UnitKind::Trooper => 80.0,
            UnitKind::RocketTrooper => 70.0,
            UnitKind::Scout => 160.0,
            UnitKind::Tank => 70.0,
            UnitKind::Hovertank => 110.0,
        }
    }

    /// The unit's gun, if it has one. Workers don't fight.
    pub fn weapon(self) -> Option<WeaponStats> {
        use WeaponKind::*;
        let (range, damage, cooldown, kind) = match self {
            UnitKind::Worker => return None,
            UnitKind::Trooper => (160.0, 6.0, 0.8, Bullet),
            UnitKind::RocketTrooper => (200.0, 18.0, 1.8, Rocket),
            UnitKind::Scout => (150.0, 5.0, 0.5, Bullet),
            UnitKind::Tank => (220.0, 22.0, 1.6, Shell),
            UnitKind::Hovertank => (180.0, 12.0, 1.0, Plasma),
        };
        Some(WeaponStats {
            range,
            damage,
            cooldown,
            kind,
        })
    }

    pub fn armor(self) -> ArmorClass {
        match self {
            UnitKind::Worker | UnitKind::Trooper | UnitKind::RocketTrooper => {
                ArmorClass::Infantry
            }
            UnitKind::Scout | UnitKind::Hovertank => ArmorClass::LightVehicle,
            UnitKind::Tank => ArmorClass::HeavyVehicle,
        }
    }

    pub fn max_health(self) -> u32 {
        // Placeholder values: real stats come from a data file in chapter 12.
        match self {
            UnitKind::Worker => 40,
            UnitKind::Trooper => 60,
            UnitKind::RocketTrooper => 50,
            UnitKind::Scout => 80,
            UnitKind::Tank => 200,
            UnitKind::Hovertank => 150,
        }
    }
}

/// The army each team starts with. A fixed army for now: from chapter 13 teams
/// start with a command center and a few workers, and build the rest.
const STARTING_ARMY: [(UnitKind, usize); 6] = [
    (UnitKind::Worker, 4),
    (UnitKind::Trooper, 4),
    (UnitKind::RocketTrooper, 2),
    (UnitKind::Scout, 2),
    (UnitKind::Tank, 2),
    (UnitKind::Hovertank, 1),
];

pub struct UnitsPlugin;

impl Plugin for UnitsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            spawn_starting_armies.run_if(resource_added::<Grid>),
        );
    }
}

/// Spawns a unit with everything it needs. Bevy adds the required components
/// (`Transform`, `Visibility`, `Order`) by itself.
pub fn spawn_unit(
    commands: &mut Commands,
    kind: UnitKind,
    team: Team,
    position: Vec2,
    atlas: &SpriteAtlas,
) -> Entity {
    let mut sprite = atlas.sprite(kind.sprite().index(team.color()), TILE_SIZE);
    // Every unit sprite faces east; the red team starts in the east, so it
    // faces west, towards the enemy.
    sprite.flip_x = team == Team::Red;
    let mut unit = commands.spawn((
        kind,
        team,
        Health::full(kind.max_health()),
        sprite,
        Transform::from_translation(position.extend(UNIT_Z)),
    ));
    // Only some units are armed: the weapon is a component of its own, so
    // combat systems never see the others.
    if let Some(stats) = kind.weapon() {
        unit.insert(Weapon {
            stats,
            cooldown_left: 0.0,
        });
    }
    unit.id()
}

fn spawn_starting_armies(
    mut commands: Commands,
    map: Res<MapData>,
    grid: Res<Grid>,
    atlas: Res<SpriteAtlas>,
) {
    let unit_count = STARTING_ARMY.iter().map(|(_, count)| count).sum();

    for team in Team::ALL {
        let start = map.starts[team.start_index()];
        let cells = grid.cells_around(start, MovementLayer::Ground, unit_count);
        let kinds = STARTING_ARMY
            .iter()
            .flat_map(|&(kind, count)| std::iter::repeat_n(kind, count));
        for (kind, cell) in kinds.zip(cells) {
            spawn_unit(
                &mut commands,
                kind,
                team,
                grid.cell_center(cell),
                &atlas,
            );
        }
    }
}
