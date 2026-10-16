//! The AI's army: what to train, in answer to the enemy's army.

use bevy::prelude::*;

use super::{AiPlayer, Producers, ready_to_think};
use crate::economy::Treasury;
use crate::stats::Stats;
use crate::structures::{
    FinishedStructures, StructureKind, enqueue, owns_finished,
};
use crate::units::{Armor, ArmorClass, Locomotion, Team, UnitKind};

/// Units the AI keeps queued in each structure.
const QUEUE_LENGTH: usize = 2;
/// The most hovertanks the AI keeps for its raids.
const MAX_HOVERTANKS: usize = 3;
/// One barracks unit in this many is a rocket trooper, whatever the enemy.
const ROCKET_EVERY: usize = 3;
/// One factory unit in this many is a scout, against infantry.
const SCOUT_EVERY: usize = 4;

/// What the AI sees of the enemy army, and of its own.
#[derive(Clone, Copy, Debug, Default)]
struct ArmyCounts {
    enemy_infantry: usize,
    enemy_vehicles: usize,
    own_hovertanks: usize,
    has_lab: bool,
}

/// The unit a structure should train next. `turn` counts the units the
/// AI has queued, to mix them.
fn choose_unit(
    structure: StructureKind,
    army: &ArmyCounts,
    turn: usize,
) -> Option<UnitKind> {
    match structure {
        StructureKind::Barracks => {
            Some(if army.enemy_vehicles > army.enemy_infantry {
                // Rockets against vehicles.
                UnitKind::RocketTrooper
            } else if turn % ROCKET_EVERY == ROCKET_EVERY - 1 {
                UnitKind::RocketTrooper
            } else {
                UnitKind::Trooper
            })
        }
        StructureKind::Factory => {
            Some(if army.has_lab && army.own_hovertanks < MAX_HOVERTANKS {
                // Hovertanks raid across the canals.
                UnitKind::Hovertank
            } else if turn % SCOUT_EVERY == SCOUT_EVERY - 1
                && army.enemy_infantry > army.enemy_vehicles
            {
                UnitKind::Scout
            } else {
                UnitKind::Tank
            })
        }
        _ => None,
    }
}

/// Keeps the AI's structures training units, chosen against the enemy's
/// army.
pub fn manage_production(
    time: Res<Time>,
    mut elapsed: Local<f32>,
    mut turn: Local<usize>,
    ais: Query<&AiPlayer>,
    stats: Res<Stats>,
    mut treasury: ResMut<Treasury>,
    finished: FinishedStructures,
    mut producers: Producers,
    units: Query<(&Team, &Armor, Option<&UnitKind>), With<Locomotion>>,
) {
    if !ready_to_think(ais.iter(), &mut elapsed, time.delta_secs()) {
        return;
    }

    for ai in &ais {
        let team = ai.team;
        let mut army = count_armies(&units, team);
        army.has_lab = owns_finished(&finished, team, StructureKind::Lab);
        let owns = |required| owns_finished(&finished, team, required);
        for (owner, kind, mut producer) in &mut producers {
            if *owner != team || producer.queue.len() >= QUEUE_LENGTH {
                continue;
            }
            producer.rally = ai.rally;
            let Some(unit) = choose_unit(*kind, &army, *turn) else {
                continue;
            };
            let queued =
                enqueue(&mut producer, unit, team, &stats, &mut treasury, owns);
            if queued.is_err() {
                continue;
            }
            *turn += 1;
            army.own_hovertanks += usize::from(unit == UnitKind::Hovertank);
        }
    }
}

/// Counts the enemy's infantry and vehicles, and the team's hovertanks.
fn count_armies(
    units: &Query<(&Team, &Armor, Option<&UnitKind>), With<Locomotion>>,
    team: Team,
) -> ArmyCounts {
    let mut army = ArmyCounts::default();
    for (owner, armor, kind) in units {
        if *owner == team {
            if kind == Some(&UnitKind::Hovertank) {
                army.own_hovertanks += 1;
            }
        } else if armor.0 == ArmorClass::Infantry {
            army.enemy_infantry += 1;
        } else {
            army.enemy_vehicles += 1;
        }
    }
    army
}
