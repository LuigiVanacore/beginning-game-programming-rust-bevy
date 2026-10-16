//! Training over time: the front unit of each queue takes its supply,
//! trains, and walks out to the rally point. Also draws the progress bars
//! and rally points.

use bevy::prelude::*;

use super::placement::exit_cell;
use super::{Footprint, Producer, UnderConstruction};
use crate::TILE_SIZE;
use crate::atlas::SpriteAtlas;
use crate::economy::Supply;
use crate::map::Grid;
use crate::movement::plan_route;
use crate::orders::Order;
use crate::selection::Selected;
use crate::stats::{Stats, UnitStats};
use crate::units::{PLAYER_TEAM, Team, UnitKind, spawn_unit};

const PROGRESS_COLOR: Color = Color::srgb(0.95, 0.85, 0.2);
const RALLY_COLOR: Color = Color::srgba(0.3, 1.0, 0.4, 0.5);

pub(super) fn advance_production(
    mut commands: Commands,
    time: Res<Time>,
    grid: Res<Grid>,
    stats: Res<Stats>,
    atlas: Res<SpriteAtlas>,
    supply: Res<Supply>,
    mut producers: Query<
        (&Footprint, &Team, &mut Producer),
        Without<UnderConstruction>,
    >,
) {
    let mut free_supply = FreeSupply::new(&supply);
    for (footprint, team, mut producer) in &mut producers {
        let Some(&unit) = producer.queue.front() else {
            continue;
        };
        let unit_stats = stats.unit(unit);
        if !producer.started {
            if !free_supply.take(*team, unit_stats.supply) {
                continue; // Supply blocked: build a generator.
            }
            producer.started = true;
        }
        producer.progress += time.delta_secs();
        if producer.progress < unit_stats.build_time {
            continue;
        }
        let Some(position) = release_unit(&grid, *footprint, &mut producer)
        else {
            // Walled in: the finished unit waits for a free cell.
            producer.progress = unit_stats.build_time;
            continue;
        };
        let new_unit =
            spawn_unit(&mut commands, &stats, &atlas, unit, *team, position);
        send_to_rally(
            &mut commands,
            &grid,
            new_unit,
            position,
            &producer,
            unit_stats,
        );
    }
}

/// The free supply of each team, minus the supply taken by units that
/// started this frame: two structures must not both take the last free
/// slot.
struct FreeSupply<'a> {
    supply: &'a Supply,
    taken: [u32; 2],
}

impl<'a> FreeSupply<'a> {
    fn new(supply: &'a Supply) -> Self {
        FreeSupply {
            supply,
            taken: [0; 2],
        }
    }

    /// Takes `amount` of the team's free supply: false if there isn't
    /// enough.
    fn take(&mut self, team: Team, amount: u32) -> bool {
        let taken = &mut self.taken[team.index()];
        if self.supply.free(team).saturating_sub(*taken) < amount {
            return false;
        }
        *taken += amount;
        true
    }
}

/// Takes the finished unit off the queue, and returns where it appears:
/// next to the structure, on the side of the rally point. Leaves the queue
/// as it is if every cell around the structure is blocked.
fn release_unit(
    grid: &Grid,
    footprint: Footprint,
    producer: &mut Producer,
) -> Option<Vec2> {
    let towards = producer.rally.unwrap_or(grid.world_size() / 2.0);
    let exit = exit_cell(grid, footprint, towards)?;
    producer.queue.pop_front();
    producer.restart();
    Some(grid.cell_center(exit))
}

/// Orders a new unit to walk to its structure's rally point, if any.
fn send_to_rally(
    commands: &mut Commands,
    grid: &Grid,
    unit: Entity,
    position: Vec2,
    producer: &Producer,
    unit_stats: &UnitStats,
) {
    if let Some(rally) = producer.rally
        && let Some(path) = plan_route(grid, position, rally, unit_stats.layer)
    {
        commands.entity(unit).insert((Order::Move, path));
    }
}

/// A thin bar below every structure of the player that is training a unit.
pub(super) fn draw_production_progress(
    stats: Option<Res<Stats>>,
    producers: Query<(&Footprint, &Team, &Producer)>,
    mut gizmos: Gizmos,
) {
    let Some(stats) = stats else {
        return;
    };
    for (footprint, team, producer) in &producers {
        let Some(&unit) = producer.queue.front() else {
            continue;
        };
        if *team == PLAYER_TEAM {
            draw_progress_bar(&mut gizmos, *footprint, producer, &stats, unit);
        }
    }
}

/// The bar of one structure, and one dot per queued unit after the first.
fn draw_progress_bar(
    gizmos: &mut Gizmos,
    footprint: Footprint,
    producer: &Producer,
    stats: &Stats,
    unit: UnitKind,
) {
    let fraction = producer.progress / stats.unit(unit).build_time;
    let left = draw_bar_below(gizmos, footprint, fraction, PROGRESS_COLOR);
    for queued in 1..producer.queue.len() {
        let dot = left + Vec2::new(queued as f32 * 8.0, -6.0);
        gizmos.circle_2d(dot, 2.0, PROGRESS_COLOR);
    }
}

/// A thin bar below a structure, filled to `fraction` (0 to 1) with
/// `color`. Returns the left end of the bar.
pub fn draw_bar_below(
    gizmos: &mut Gizmos,
    footprint: Footprint,
    fraction: f32,
    color: Color,
) -> Vec2 {
    let width = footprint.size.x as f32 * TILE_SIZE * 0.8;
    let half_height = footprint.size.y as f32 * TILE_SIZE / 2.0;
    let left = footprint.center() + Vec2::new(-width / 2.0, -half_height - 6.0);
    gizmos.line_2d(left, left + Vec2::new(width, 0.0), Color::BLACK);
    let filled = width * fraction.clamp(0.0, 1.0);
    gizmos.line_2d(left, left + Vec2::new(filled, 0.0), color);
    left
}

pub(super) fn draw_rally_points(
    producers: Query<(&Footprint, &Producer), With<Selected>>,
    mut gizmos: Gizmos,
) {
    for (footprint, producer) in &producers {
        if let Some(rally) = producer.rally {
            gizmos.line_2d(footprint.center(), rally, RALLY_COLOR);
            gizmos.circle_2d(rally, 8.0, RALLY_COLOR);
        }
    }
}
