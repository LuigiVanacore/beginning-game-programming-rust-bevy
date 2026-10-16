//! The AI's economy: keep the workers busy, train more of them, and decide
//! what to build next ([`planning`]) and where ([`building`]).

mod building;
mod planning;
mod workforce;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::{AiPlayer, Producers, home, ready_to_think};
use crate::atlas::SpriteAtlas;
use crate::construction::{Bodies, bodies};
use crate::economy::{Deposit, Harvester, Supply, Treasury};
use crate::map::Grid;
use crate::orders::Order;
use crate::stats::Stats;
use crate::structures::{Footprint, StructureKind, UnderConstruction};
use crate::units::Team;
use building::{
    BuildContext, count_structures, keep_site_staffed, start_structure,
};
use planning::{BaseCounts, next_structure};
use workforce::{send_idle_to_harvest, train_worker, workers_of};

/// A worker of the AI: id, position, order.
pub(super) type Worker = (Entity, Vec2, Order);

/// Every worker on the map, with its position, team and order.
pub(super) type Workers<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static Transform, &'static Team, &'static Order),
    With<Harvester>,
>;

pub(super) type Structures<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Team,
        &'static StructureKind,
        &'static Footprint,
        Has<UnderConstruction>,
    ),
>;

/// What the AI's economy reads and changes: Bevy fills every field, as if
/// each were a parameter of the system.
#[derive(SystemParam)]
pub struct AiEconomy<'w, 's> {
    commands: Commands<'w, 's>,
    stats: Res<'w, Stats>,
    treasury: ResMut<'w, Treasury>,
    supply: Res<'w, Supply>,
    grid: ResMut<'w, Grid>,
    atlas: Res<'w, SpriteAtlas>,
    workers: Workers<'w, 's>,
    deposits: Query<'w, 's, (Entity, &'static Transform), With<Deposit>>,
    structures: Structures<'w, 's>,
    producers: Producers<'w, 's>,
    bodies: Bodies<'w, 's>,
}

/// The AI's economy: idle workers harvest, the command center trains more
/// workers, and one structure at a time gets built.
pub fn manage_economy(
    time: Res<Time>,
    mut elapsed: Local<f32>,
    ais: Query<&AiPlayer>,
    mut economy: AiEconomy,
) {
    if !ready_to_think(ais.iter(), &mut elapsed, time.delta_secs()) {
        return;
    }
    let units = bodies(&economy.bodies);
    for ai in &ais {
        economy.take_turn(ai, &units);
    }
}

impl AiEconomy<'_, '_> {
    /// One turn of one AI player.
    fn take_turn(&mut self, ai: &AiPlayer, units: &[(Vec2, f32)]) {
        let team = ai.team;
        let Some(home) = self.home(team) else {
            return; // No base left.
        };
        let own_workers = workers_of(&self.workers, team);

        // 1. Idle workers harvest the crystals closest to the base.
        send_idle_to_harvest(
            &mut self.commands,
            &own_workers,
            &self.deposits,
            home,
        );
        // 2. More workers, one at a time, up to the target.
        if own_workers.len() < ai.settings.worker_target {
            let treasury = &mut self.treasury;
            train_worker(&mut self.producers, team, &self.stats, treasury);
        }
        // 3. One construction at a time.
        let context = BuildContext {
            team,
            home,
            workers: &own_workers,
            units,
        };
        self.build_next(ai, &context);
    }

    /// Keeps the current construction site staffed or, with none, starts
    /// the next structure the AI's plan asks for.
    fn build_next(&mut self, ai: &AiPlayer, context: &BuildContext) {
        let team = context.team;
        let structures = &self.structures;
        let commands = &mut self.commands;
        if keep_site_staffed(commands, structures, team, context.workers) {
            return;
        }
        let base = self.base_counts(team, context.workers.len());
        let Some(kind) = next_structure(&base, &ai.settings) else {
            return;
        };
        start_structure(
            &mut self.commands,
            &mut self.grid,
            &self.stats,
            &self.atlas,
            &mut self.treasury,
            context,
            kind,
        );
    }

    /// The center of the team's base, if it has one.
    fn home(&self, team: Team) -> Option<Vec2> {
        let footprints = self
            .structures
            .iter()
            .map(|(_, team, kind, footprint, _)| (*team, *kind, *footprint));
        home(footprints, team)
    }

    /// What the planner needs to know about the team's base.
    fn base_counts(&self, team: Team, workers: usize) -> BaseCounts {
        let structures = &self.structures;
        BaseCounts {
            workers,
            crystals: self.treasury.crystals(team),
            supply_used: self.supply.used(team),
            supply_limit: self.supply.limit(team),
            max_supply: self.stats.economy.max_supply,
            barracks: count_structures(
                structures,
                team,
                StructureKind::Barracks,
            ),
            labs: count_structures(structures, team, StructureKind::Lab),
            turrets: count_structures(structures, team, StructureKind::Turret),
        }
    }
}
