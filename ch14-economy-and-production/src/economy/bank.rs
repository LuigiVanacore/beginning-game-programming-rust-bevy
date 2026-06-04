//! The two numbers every team watches: crystals in the treasury, and the
//! supply used out of the supply available.

use bevy::prelude::*;

use crate::stats::Stats;
use crate::structures::{Producer, StructureKind};
use crate::units::{PLAYER_TEAM, SupplyCost, Team};

/// The crystals of each team.
#[derive(Resource, Debug)]
pub struct Treasury {
    crystals: [u32; 2],
}

impl Treasury {
    /// A treasury where every team has `starting_crystals`.
    pub fn new(starting_crystals: u32) -> Treasury {
        Treasury {
            crystals: [starting_crystals; 2],
        }
    }

    /// The crystals `team` has.
    pub fn crystals(&self, team: Team) -> u32 {
        self.crystals[team.index()]
    }

    /// Gives `amount` crystals to `team`.
    pub fn add(&mut self, team: Team, amount: u32) {
        self.crystals[team.index()] += amount;
    }

    /// Takes `amount` crystals if the team has them; returns whether it did.
    pub fn spend(&mut self, team: Team, amount: u32) -> bool {
        let crystals = &mut self.crystals[team.index()];
        if *crystals < amount {
            return false;
        }
        *crystals -= amount;
        true
    }
}

/// Supply used and available, per team, recomputed every frame.
#[derive(Resource, Debug, Default, PartialEq)]
pub struct Supply {
    used: [u32; 2],
    limit: [u32; 2],
}

impl Supply {
    /// The supply `team` uses.
    pub fn used(&self, team: Team) -> u32 {
        self.used[team.index()]
    }

    /// The supply `team`'s structures provide.
    pub fn limit(&self, team: Team) -> u32 {
        self.limit[team.index()]
    }

    /// The supply `team` has left for new units.
    pub fn free(&self, team: Team) -> u32 {
        self.limit(team).saturating_sub(self.used(team))
    }
}

/// Counts the supply of every team: units, units in training, and what
/// the finished structures provide.
pub(super) fn update_supply(
    mut supply: ResMut<Supply>,
    stats: Res<Stats>,
    units: Query<(&Team, &SupplyCost)>,
    structures: Query<(&Team, &StructureKind)>,
    producers: Query<(&Team, &Producer)>,
) {
    let mut used = [0; 2];
    let mut limit = [0; 2];
    for (team, cost) in &units {
        used[team.index()] += cost.0;
    }
    // A unit in production already holds its supply.
    for (team, producer) in &producers {
        if producer.started
            && let Some(&unit) = producer.queue.front()
        {
            used[team.index()] += stats.unit(unit).supply;
        }
    }
    for (team, kind) in &structures {
        limit[team.index()] += stats.structure(*kind).supply;
    }
    for team in Team::ALL {
        limit[team.index()] = limit[team.index()].min(stats.economy.max_supply);
    }
    // Written only when a number changes, so that `is_changed` means it.
    supply.set_if_neq(Supply { used, limit });
}

/// Shows the player's crystals and supply in the window title, until the
/// HUD of chapter 16 takes over.
pub(super) fn show_economy_in_title(
    treasury: Res<Treasury>,
    supply: Res<Supply>,
    mut window: Single<&mut Window>,
) {
    let title = format!(
        "Dustfall | Crystals: {} | Supply: {}/{}",
        treasury.crystals(PLAYER_TEAM),
        supply.used(PLAYER_TEAM),
        supply.limit(PLAYER_TEAM),
    );
    // Writing through `window` marks it as changed: only when needed.
    if window.title != title {
        window.title = title;
    }
}
