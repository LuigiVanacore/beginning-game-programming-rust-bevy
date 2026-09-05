//! The player's training orders: queueing and cancelling units, and moving
//! rally points.

use bevy::prelude::*;

use super::{Producer, StructureKind, UnderConstruction};
use crate::camera::WorldCursor;
use crate::economy::Treasury;
use crate::orders::{CommandMode, Notice, PlayerCommand};
use crate::selection::Selected;
use crate::stats::Stats;
use crate::units::{PLAYER_TEAM, Team, UnitKind};

/// The finished structures the player has selected that can train.
type SelectedProducers<'w, 's> = Query<
    'w,
    's,
    (&'static StructureKind, &'static Team, &'static mut Producer),
    (With<Selected>, Without<UnderConstruction>),
>;

/// Every finished structure, to check the requirements of a unit.
pub type FinishedStructures<'w, 's> = Query<
    'w,
    's,
    (&'static Team, &'static StructureKind),
    Without<UnderConstruction>,
>;

/// Trains or cancels units in the selected structures, on the player's
/// commands (the keys or the command card). A unit is paid for when it
/// enters the queue, and refunded if cancelled.
pub(super) fn queue_units(
    mut player_commands: MessageReader<PlayerCommand>,
    mut notices: MessageWriter<Notice>,
    stats: Res<Stats>,
    mut treasury: ResMut<Treasury>,
    mut producers: SelectedProducers,
    finished: FinishedStructures,
) {
    for command in player_commands.read() {
        let refund = match *command {
            PlayerCommand::Train(slot) => {
                let owns = |kind| owns_finished(&finished, PLAYER_TEAM, kind);
                if let Err(reason) =
                    train(slot, &stats, &mut treasury, &mut producers, owns)
                {
                    notices.write(Notice(reason.to_string()));
                }
                None
            }
            PlayerCommand::CancelQueued { structure, index } => {
                cancel_queued(&mut producers, structure, index)
            }
            PlayerCommand::CancelTraining => cancel_last(&mut producers),
            _ => None,
        };
        if let Some(unit) = refund {
            treasury.add(PLAYER_TEAM, stats.unit(unit).cost);
        }
    }
}

/// Puts the unit of card `slot` in one of the selected structures.
fn train(
    slot: usize,
    stats: &Stats,
    treasury: &mut Treasury,
    producers: &mut SelectedProducers,
    owns: impl Fn(StructureKind) -> bool,
) -> Result<(), &'static str> {
    // A mixed selection trains in one kind of structure: the first in the
    // order of `StructureKind`, the same kind whose units the card shows.
    let Some(chosen) = producers
        .iter()
        .filter(|(_, team, _)| **team == PLAYER_TEAM)
        .map(|(kind, ..)| *kind)
        .min()
    else {
        return Ok(());
    };
    // Of the selected structures of that kind, the one with the shortest
    // queue gets the unit.
    let Some((kind, team, mut producer)) = producers
        .iter_mut()
        .filter(|(structure, team, _)| {
            **team == PLAYER_TEAM
                && **structure == chosen
                && stats.structure(**structure).produces.len() > slot
        })
        .min_by_key(|(_, _, producer)| producer.queue.len())
    else {
        return Ok(());
    };
    let unit = stats.structure(*kind).produces[slot];
    enqueue(&mut producer, unit, *team, stats, treasury, owns)
}

/// Removes the unit at `index` of a structure's queue, if the player owns
/// the structure, and returns it to be refunded.
fn cancel_queued(
    producers: &mut SelectedProducers,
    structure: Entity,
    index: usize,
) -> Option<UnitKind> {
    let (_, team, mut producer) = producers.get_mut(structure).ok()?;
    if *team != PLAYER_TEAM {
        return None;
    }
    let unit = producer.queue.remove(index)?;
    // The first unit was in training: the next starts afresh.
    if index == 0 {
        producer.restart();
    }
    Some(unit)
}

/// The selected structure with the longest queue loses its last unit,
/// which is returned to be refunded.
fn cancel_last(producers: &mut SelectedProducers) -> Option<UnitKind> {
    let (_, _, mut producer) = producers
        .iter_mut()
        .filter(|(_, team, producer)| {
            **team == PLAYER_TEAM && !producer.queue.is_empty()
        })
        .max_by_key(|(_, _, producer)| producer.queue.len())?;
    let unit = producer.queue.pop_back();
    if producer.queue.is_empty() {
        producer.restart();
    }
    unit
}

/// Puts a unit in a structure's queue and pays for it, if the team owns
/// the required structure, the queue has room and the crystals suffice.
fn enqueue(
    producer: &mut Producer,
    unit: UnitKind,
    team: Team,
    stats: &Stats,
    treasury: &mut Treasury,
    owns: impl Fn(StructureKind) -> bool,
) -> Result<(), &'static str> {
    if let Some(required) = stats.unit(unit).requires
        && !owns(required)
    {
        return Err("A required structure is missing");
    }
    if producer.queue.len() >= stats.economy.max_queue {
        return Err("The queue is full");
    }
    if !treasury.spend(team, stats.unit(unit).cost) {
        return Err("Not enough crystals");
    }
    producer.queue.push_back(unit);
    Ok(())
}

/// Whether `team` owns a finished structure of `kind`: units like the
/// hovertank require one.
pub fn owns_finished(
    structures: &FinishedStructures,
    team: Team,
    kind: StructureKind,
) -> bool {
    structures
        .iter()
        .any(|(owner, structure)| *owner == team && *structure == kind)
}

/// A right click with structures selected moves their rally point.
pub(super) fn set_rally_points(
    buttons: Res<ButtonInput<MouseButton>>,
    world_cursor: Res<WorldCursor>,
    mode: Res<CommandMode>,
    mut producers: Query<(&Team, &mut Producer), With<Selected>>,
) {
    // In another mode, a right click cancels the mode: it is not a rally.
    if !buttons.just_pressed(MouseButton::Right) || *mode != CommandMode::Normal
    {
        return;
    }
    let Some(cursor) = world_cursor.0 else {
        return;
    };
    for (team, mut producer) in &mut producers {
        if *team == PLAYER_TEAM {
            producer.rally = Some(cursor);
        }
    }
}
