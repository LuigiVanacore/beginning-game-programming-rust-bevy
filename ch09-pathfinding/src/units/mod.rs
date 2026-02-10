//! Units: the components every unit carries and the starting armies. The
//! [`team`]s and health ([`combat_stats`]) live in their own modules.

mod combat_stats;
mod team;

use bevy::prelude::*;

use crate::TILE_SIZE;
use crate::atlas::{SpriteAtlas, UnitSprite};
use crate::map::{Grid, MapData, MovementLayer};
pub use combat_stats::Health;
pub use team::{PLAYER_TEAM, Team};

/// Units are drawn above the terrain and the props.
const UNIT_Z: f32 = 2.0;

/// What a unit is. Its stats derive from it.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[require(Transform, Visibility)]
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

/// Everything a new unit needs. Bevy adds the required components
/// (`Transform`, `Visibility`) by itself.
pub fn unit_bundle(
    kind: UnitKind,
    team: Team,
    position: Vec2,
    atlas: &SpriteAtlas,
) -> impl Bundle {
    let mut sprite = atlas.sprite(kind.sprite().index(team.color()), TILE_SIZE);
    // Every unit sprite faces east; the red team starts in the east, so it
    // faces west, towards the enemy.
    sprite.flip_x = team == Team::Red;
    (
        kind,
        team,
        Health::full(kind.max_health()),
        sprite,
        Transform::from_translation(position.extend(UNIT_Z)),
    )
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
            commands.spawn(unit_bundle(
                kind,
                team,
                grid.cell_center(cell),
                &atlas,
            ));
        }
    }
}
