//! Putting structures on the grid: spawning them, finding free sites, and
//! freeing their cells when they disappear.

use std::collections::{HashSet, VecDeque};

use bevy::prelude::*;

use super::{Footprint, Producer, STRUCTURE_Z, StructureKind};
use crate::TILE_SIZE;
use crate::atlas::SpriteAtlas;
use crate::map::{Grid, MovementLayer};
use crate::movement::approach_cell;
use crate::orders::Order;
use crate::stats::Stats;
use crate::units::{Armor, ArmorClass, Body, Health, Team, Weapon};

/// Spawns a structure on `anchor` and marks its cells as blocked.
pub fn spawn_structure(
    commands: &mut Commands,
    grid: &mut Grid,
    stats: &Stats,
    atlas: &SpriteAtlas,
    kind: StructureKind,
    team: Team,
    anchor: UVec2,
) -> Entity {
    let footprint = Footprint::of(kind, anchor);
    for cell in footprint.cells() {
        grid.set_blocked(cell, true);
    }
    let structure_stats = stats.structure(kind);
    let size = kind.size().as_vec2() * TILE_SIZE;

    let mut structure = commands.spawn((
        kind,
        team,
        footprint,
        Health::full(structure_stats.health),
        Body {
            radius: size.x * 0.47,
        },
        Armor(ArmorClass::Structure),
        atlas.sprite(kind.sprite().index(), size.x),
        Transform::from_translation(footprint.center().extend(STRUCTURE_Z)),
        // The art has no team colors for structures: a colored pad under
        // the building tells them apart. (Chapter 24 recolors the art with
        // a shader.)
        children![team_pad(team, size)],
    ));
    if !structure_stats.produces.is_empty() {
        structure.insert(Producer::default());
    }
    // A turret fights like a unit that can't move: with a weapon and an
    // idle order, the combat systems treat it like any other fighter.
    if let Some(weapon) = structure_stats.weapon {
        structure.insert((
            Weapon {
                stats: weapon,
                cooldown_left: 0.0,
            },
            Order::Idle,
        ));
    }
    structure.id()
}

/// A pad in the team's color, under a structure `size` wide and tall.
fn team_pad(team: Team, size: Vec2) -> impl Bundle {
    (
        Sprite::from_color(team.display_color().with_alpha(0.45), size - 4.0),
        Transform::from_xyz(0.0, 0.0, -0.1),
    )
}

/// Observer: when a structure disappears, its cells become free again.
pub(super) fn free_footprint(
    remove: On<Remove<Footprint>>,
    footprints: Query<&Footprint>,
    grid: Option<ResMut<Grid>>,
) {
    let (Ok(footprint), Some(mut grid)) = (footprints.get(remove.entity), grid)
    else {
        return;
    };
    for cell in footprint.cells() {
        grid.set_blocked(cell, false);
    }
}

/// Whether a structure fits on `anchor`: every cell must be free ground.
pub fn site_is_free(grid: &Grid, anchor: UVec2, size: UVec2) -> bool {
    let footprint = Footprint { anchor, size };
    footprint.cells().all(|cell| {
        grid.cell(cell.as_ivec2())
            .is_some_and(|cell| grid.is_passable(cell, MovementLayer::Ground))
    })
}

/// The free site closest to `near`, searching outwards.
pub fn find_site(grid: &Grid, near: UVec2, size: UVec2) -> Option<UVec2> {
    search_outwards(grid, near, f32::INFINITY, |anchor| {
        site_is_free(grid, anchor, size)
    })
}

/// The cell closest to `near` that `accept` takes, searching outwards one
/// ring of neighbors at a time, up to `max_cells` cells away.
pub fn search_outwards(
    grid: &Grid,
    near: UVec2,
    max_cells: f32,
    accept: impl Fn(UVec2) -> bool,
) -> Option<UVec2> {
    let mut visited = HashSet::from([near]);
    let mut queue = VecDeque::from([near]);
    while let Some(anchor) = queue.pop_front() {
        if accept(anchor) {
            return Some(anchor);
        }
        if anchor.as_vec2().distance(near.as_vec2()) > max_cells {
            continue;
        }
        for offset in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
            if let Some(next) = grid.cell(anchor.as_ivec2() + offset)
                && visited.insert(next)
            {
                queue.push_back(next);
            }
        }
    }
    None
}

/// The free cell next to a structure where its new units appear: on the
/// side facing `towards`.
pub(super) fn exit_cell(
    grid: &Grid,
    footprint: Footprint,
    towards: Vec2,
) -> Option<UVec2> {
    let radius = footprint.size.max_element() as f32 * TILE_SIZE / 2.0;
    approach_cell(
        grid,
        footprint.center(),
        radius,
        towards,
        MovementLayer::Ground,
    )
}
