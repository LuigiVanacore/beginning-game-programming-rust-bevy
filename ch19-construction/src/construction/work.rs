//! The work on a site: workers walk to it and build it, and its health
//! grows with the work.

use std::collections::HashMap;

use bevy::prelude::*;

use super::STARTING_HEALTH;
use crate::map::Grid;
use crate::movement::{Path, WORK_REACH, walk_within};
use crate::orders::Order;
use crate::stats::Stats;
use crate::structures::{
    Footprint, StructureKind, UnderConstruction, draw_bar_below,
};
use crate::units::{Body, Health, Locomotion};

const PROGRESS_COLOR: Color = Color::srgb(0.4, 0.8, 1.0);

type Sites<'w, 's> = Query<
    'w,
    's,
    (
        &'static Transform,
        &'static Body,
        &'static StructureKind,
        &'static mut UnderConstruction,
        &'static mut Health,
        &'static mut Sprite,
    ),
>;

/// Workers walk to their site and build it; every worker at a site adds its
/// time, so two workers build twice as fast.
pub(super) fn build(
    mut commands: Commands,
    time: Res<Time>,
    grid: Res<Grid>,
    stats: Res<Stats>,
    mut workers: Query<(
        Entity,
        &Transform,
        &Locomotion,
        &mut Order,
        Option<&Path>,
    )>,
    mut sites: Sites,
) {
    let mut work: HashMap<Entity, f32> = HashMap::new();
    for (worker, transform, locomotion, mut order, path) in &mut workers {
        let Order::Build(site) = *order else {
            continue;
        };
        let Ok((site_transform, body, ..)) = sites.get(site) else {
            // Finished or destroyed.
            *order = Order::Idle;
            continue;
        };
        let walker =
            (worker, transform.translation.truncate(), locomotion.layer);
        let target = (site_transform.translation.truncate(), body.radius);
        // Within reach, the worker stops and works; too far, it walks.
        if walk_within(&mut commands, &grid, walker, path, target, WORK_REACH) {
            *work.entry(site).or_default() += time.delta_secs();
        }
    }
    apply_work(&mut commands, &mut sites, &stats, work);
}

/// Adds this frame's work to each site; a finished site stops being one.
fn apply_work(
    commands: &mut Commands,
    sites: &mut Sites,
    stats: &Stats,
    work: HashMap<Entity, f32>,
) {
    for (site, seconds) in work {
        if let Ok((_, _, kind, construction, health, mut sprite)) =
            sites.get_mut(site)
        {
            let build_time = stats.structure(*kind).build_time;
            let done = add_work(construction, health, seconds, build_time);
            if done {
                commands.entity(site).remove::<UnderConstruction>();
                sprite.color = Color::WHITE;
            }
        }
    }
}

/// Adds `seconds` of work to a site, and returns whether it is finished.
/// Health grows with the work, from the starting fraction to full. It gains
/// the difference between the targets after and before this work, so
/// rounding never adds up over the frames.
fn add_work(
    mut construction: Mut<UnderConstruction>,
    mut health: Mut<Health>,
    seconds: f32,
    build_time: f32,
) -> bool {
    let max = health.max as f32;
    let target = |progress: f32| {
        (max * (1.0 - STARTING_HEALTH) * (progress / build_time).min(1.0))
            as u32
    };
    let gained =
        target(construction.progress + seconds) - target(construction.progress);
    construction.progress += seconds;
    health.current = (health.current + gained).min(health.max);
    let done = construction.progress >= build_time;
    if done {
        health.current = health.max;
    }
    done
}

/// A blue bar below every site, filling up as it is built.
pub(super) fn draw_construction_progress(
    stats: Option<Res<Stats>>,
    sites: Query<(&Footprint, &StructureKind, &UnderConstruction)>,
    mut gizmos: Gizmos,
) {
    let Some(stats) = stats else {
        return;
    };
    for (footprint, kind, construction) in &sites {
        let fraction =
            construction.progress / stats.structure(*kind).build_time;
        draw_bar_below(&mut gizmos, *footprint, fraction, PROGRESS_COLOR);
    }
}
