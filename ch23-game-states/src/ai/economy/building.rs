//! The AI's construction: starting a structure, keeping its site staffed,
//! and choosing where it goes.

use bevy::prelude::*;

use super::planning::{closest_free_worker, find_roomy_site};
use super::{Structures, Worker};
use crate::TILE_SIZE;
use crate::atlas::SpriteAtlas;
use crate::construction::start_construction;
use crate::economy::Treasury;
use crate::map::Grid;
use crate::movement::Path;
use crate::orders::Order;
use crate::stats::Stats;
use crate::structures::StructureKind;
use crate::units::Team;

/// How far in front of the base, in tiles, the AI puts its turrets.
const TURRET_AHEAD_TILES: f32 = 5.0;
/// How far behind the base, in tiles, the AI puts its other structures.
const BUILD_BEHIND_TILES: f32 = 2.5;

/// What an AI needs to know to start a building: who it is, where its base
/// is, its workers, and every unit that might stand on the site.
pub(super) struct BuildContext<'a> {
    pub(super) team: Team,
    pub(super) home: Vec2,
    pub(super) workers: &'a [Worker],
    pub(super) units: &'a [(Vec2, f32)],
}

/// Starts a structure of `kind` near the base, if the AI can afford it and
/// has a free site and a free worker; otherwise it saves up and retries.
pub(super) fn start_structure(
    commands: &mut Commands,
    grid: &mut ResMut<Grid>,
    stats: &Stats,
    atlas: &SpriteAtlas,
    treasury: &mut Treasury,
    context: &BuildContext,
    kind: StructureKind,
) {
    let team = context.team;
    let cost = stats.structure(kind).cost;
    if treasury.crystals(team) < cost {
        return; // Save up for it.
    }
    let near = build_spot(grid, context.home, kind);
    let Some(near_cell) =
        grid.world_to_cell(near.clamp(Vec2::ZERO, grid.world_size() - 1.0))
    else {
        return;
    };
    let (Some(anchor), Some(worker)) = (
        find_roomy_site(grid, near_cell, kind.size(), context.units),
        closest_free_worker(context.workers, near),
    ) else {
        return;
    };
    if !treasury.spend(team, cost) {
        return;
    }
    let site =
        start_construction(commands, grid, stats, atlas, kind, team, anchor);
    assign_builder(commands, worker, site);
}

/// Whether a site of `team` is being built. If the worker building it has
/// died, the closest free worker takes over: otherwise the site would stay
/// unfinished, and the AI would never build again.
pub(super) fn keep_site_staffed(
    commands: &mut Commands,
    structures: &Structures,
    team: Team,
    workers: &[Worker],
) -> bool {
    let Some((site, _, _, footprint, _)) = structures
        .iter()
        .find(|(_, owner, .., building)| **owner == team && *building)
    else {
        return false;
    };
    let has_builder = workers
        .iter()
        .any(|(_, _, order)| *order == Order::Build(site));
    if !has_builder
        && let Some(worker) = closest_free_worker(workers, footprint.center())
    {
        assign_builder(commands, worker, site);
    }
    true
}

/// How many structures of `kind` the team has, finished or not.
pub(super) fn count_structures(
    structures: &Structures,
    team: Team,
    kind: StructureKind,
) -> usize {
    structures
        .iter()
        .filter(|(_, owner, wanted, ..)| **owner == team && **wanted == kind)
        .count()
}

/// Turrets go in front of the base, towards the enemy; the rest behind
/// the command center.
pub(super) fn build_spot(grid: &Grid, home: Vec2, kind: StructureKind) -> Vec2 {
    let towards_center = (grid.world_size() / 2.0 - home).normalize_or_zero();
    let offset = if kind == StructureKind::Turret {
        TURRET_AHEAD_TILES
    } else {
        -BUILD_BEHIND_TILES
    };
    home + towards_center * offset * TILE_SIZE
}

pub(super) fn assign_builder(
    commands: &mut Commands,
    worker: Entity,
    site: Entity,
) {
    commands
        .entity(worker)
        .try_insert(Order::Build(site))
        .try_remove::<Path>();
}
