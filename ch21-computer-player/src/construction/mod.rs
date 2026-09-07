//! Construction: workers build new structures.
//!
//! With workers selected, the Build page of the command card picks a
//! structure and enters placement mode ([`placement`]): a [`ghost`] of
//! the structure follows the cursor, green where it fits and red where it
//! doesn't. A left click pays for it and lays down a construction site; the
//! closest selected worker walks there and builds it ([`work`]). Right click
//! or Escape cancels.

mod ghost;
mod placement;
mod work;

use bevy::prelude::*;

use crate::TILE_SIZE;
use crate::atlas::SpriteAtlas;
use crate::map::Grid;
use crate::movement::MovementSystems;
use crate::orders::OrderSystems;
use crate::stats::Stats;
use crate::structures::{
    MatchStarted, StructureKind, UnderConstruction, site_is_free,
    spawn_structure,
};
use crate::units::{Body, Health, Locomotion, Team};

/// A new site starts with this fraction of its health, and gains the rest
/// as it is built.
const STARTING_HEALTH: f32 = 0.1;

/// Sites are see-through until finished.
const SITE_ALPHA: f32 = 0.5;

/// Placing new structures, and the workers that build them.
pub struct ConstructionPlugin;

impl Plugin for ConstructionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                placement::choose_structure,
                placement::place_structure,
                ghost::update_ghost,
            )
                .chain()
                .in_set(OrderSystems)
                .run_if(resource_exists::<MatchStarted>),
        )
        .add_systems(
            Update,
            work::build
                .after(OrderSystems)
                .before(MovementSystems)
                .run_if(resource_exists::<MatchStarted>),
        )
        .add_systems(Update, work::draw_construction_progress);
    }
}

/// The bodies of every unit: a site can't cover one.
pub type Bodies<'w, 's> = Query<
    'w,
    's,
    (&'static Transform, &'static Body),
    (With<Locomotion>, Without<ghost::PlacementGhost>),
>;

/// The position and radius of every unit in `units`.
pub fn bodies(units: &Bodies) -> Vec<(Vec2, f32)> {
    units
        .iter()
        .map(|(transform, body)| {
            (transform.translation.truncate(), body.radius)
        })
        .collect()
}

/// Lays down a construction site: the structure exists and blocks its cells,
/// but it is translucent, weak, and does nothing until it is finished.
pub fn start_construction(
    commands: &mut Commands,
    grid: &mut Grid,
    stats: &Stats,
    atlas: &SpriteAtlas,
    kind: StructureKind,
    team: Team,
    anchor: UVec2,
) -> Entity {
    let site =
        spawn_structure(commands, grid, stats, atlas, kind, team, anchor);
    let health = stats.structure(kind).health;
    let mut sprite =
        atlas.sprite(kind.sprite().index(), kind.size().x as f32 * TILE_SIZE);
    sprite.color = Color::WHITE.with_alpha(SITE_ALPHA);
    commands.entity(site).insert((
        UnderConstruction::default(),
        sprite,
        Health {
            current: (health as f32 * STARTING_HEALTH) as u32,
            max: health,
        },
    ));
    site
}

/// The anchor of a structure of `size` centered on `cursor`.
fn anchor_under_cursor(cursor: Vec2, size: UVec2) -> UVec2 {
    let corner = cursor / TILE_SIZE - size.as_vec2() / 2.0;
    corner.round().max(Vec2::ZERO).as_uvec2()
}

/// A site is valid on free ground with no unit standing on it.
pub fn can_place(
    grid: &Grid,
    anchor: UVec2,
    size: UVec2,
    units: &[(Vec2, f32)],
) -> bool {
    if !site_is_free(grid, anchor, size) {
        return false;
    }
    let min = anchor.as_vec2() * TILE_SIZE;
    let area = Rect::from_corners(min, min + size.as_vec2() * TILE_SIZE);
    units.iter().all(|&(position, radius)| {
        // The closest point of the area to the unit must be out of its body.
        let closest = position.clamp(area.min, area.max);
        closest.distance(position) >= radius
    })
}
