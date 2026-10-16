//! The AI's construction plans: what to build next, where, and by whom.

use bevy::prelude::*;

use super::super::AiSettings;
use crate::construction::can_place;
use crate::map::Grid;
use crate::orders::Order;
use crate::structures::{StructureKind, search_outwards, site_is_free};

/// Free supply at which the AI builds a generator: room for the queued
/// units, and for the time a generator takes to build.
const SUPPLY_MARGIN: u32 = 4;
/// Workers the AI has before it builds a lab.
const WORKERS_BEFORE_LAB: usize = 6;
/// How many workers short of its target the AI starts building turrets.
const TURRETS_AT_WORKERS_SHORT: usize = 2;
/// Unspent crystals that call for another barracks.
const BARRACKS_SAVINGS: u32 = 400;
/// The most barracks the AI builds.
const MAX_BARRACKS: usize = 2;
/// How far from home, in cells, the AI looks for a site.
const SITE_SEARCH_CELLS: f32 = 12.0;

/// What the AI knows about its own base when it plans construction.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct BaseCounts {
    pub workers: usize,
    pub crystals: u32,
    pub supply_used: u32,
    pub supply_limit: u32,
    pub max_supply: u32,
    pub barracks: usize,
    pub labs: usize,
    pub turrets: usize,
}

/// The next structure to build, if any. The order of the checks is the
/// AI's priorities: never get stuck on supply, then technology, then
/// defense, then more production.
pub(super) fn next_structure(
    base: &BaseCounts,
    settings: &AiSettings,
) -> Option<StructureKind> {
    let supply_tight = base.supply_used + SUPPLY_MARGIN >= base.supply_limit;
    if supply_tight && base.supply_limit < base.max_supply {
        return Some(StructureKind::Generator);
    }
    if base.workers >= WORKERS_BEFORE_LAB && base.labs == 0 {
        return Some(StructureKind::Lab);
    }
    if base.workers + TURRETS_AT_WORKERS_SHORT >= settings.worker_target
        && base.turrets < settings.max_turrets
    {
        return Some(StructureKind::Turret);
    }
    if base.crystals >= BARRACKS_SAVINGS && base.barracks < MAX_BARRACKS {
        return Some(StructureKind::Barracks);
    }
    None
}

/// The worker closest to `position` that is not already building.
pub(super) fn closest_free_worker(
    workers: &[(Entity, Vec2, Order)],
    position: Vec2,
) -> Option<Entity> {
    workers
        .iter()
        .filter(|(_, _, order)| !matches!(order, Order::Build(_)))
        .min_by(|a, b| {
            a.1.distance(position).total_cmp(&b.1.distance(position))
        })
        .map(|(worker, ..)| *worker)
}

/// The free site nearest to `near` that also leaves a ring of free cells
/// around the structure, so the AI never walls in its own units.
pub(super) fn find_roomy_site(
    grid: &Grid,
    near: UVec2,
    size: UVec2,
    units: &[(Vec2, f32)],
) -> Option<UVec2> {
    let roomy = |anchor: UVec2| {
        let ring_anchor = anchor.as_ivec2() - 1;
        ring_anchor.min_element() >= 0
            && site_is_free(grid, ring_anchor.as_uvec2(), size + 2)
            && can_place(grid, anchor, size, units)
    };
    // Don't search the whole map: a site far from home is no good.
    search_outwards(grid, near, SITE_SEARCH_CELLS, roomy)
}
