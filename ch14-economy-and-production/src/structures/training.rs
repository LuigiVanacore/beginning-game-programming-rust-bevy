//! The player's training orders: queueing units, and moving rally points.

use bevy::prelude::*;

use super::{Producer, StructureKind};
use crate::camera::WorldCursor;
use crate::economy::Treasury;
use crate::orders::CommandMode;
use crate::selection::Selected;
use crate::stats::Stats;
use crate::units::{PLAYER_TEAM, Team, UnitKind};

/// The keys that train the first, second and third unit of a structure.
const TRAIN_KEYS: [KeyCode; 3] = [KeyCode::KeyQ, KeyCode::KeyW, KeyCode::KeyE];

/// The structures the player has selected that can train.
type SelectedProducers<'w, 's> = Query<
    'w,
    's,
    (&'static StructureKind, &'static Team, &'static mut Producer),
    With<Selected>,
>;

/// Q, W and E train the first, second and third unit of the selected
/// structures. The unit is paid for when it enters the queue.
pub(super) fn queue_units(
    keys: Res<ButtonInput<KeyCode>>,
    stats: Res<Stats>,
    mut treasury: ResMut<Treasury>,
    mut producers: SelectedProducers,
) {
    let Some(slot) = TRAIN_KEYS.iter().position(|&key| keys.just_pressed(key))
    else {
        return;
    };
    if let Err(reason) = train(slot, &stats, &mut treasury, &mut producers) {
        info!("cannot train: {reason}");
    }
}

/// Puts the unit of `slot` in one of the selected structures.
fn train(
    slot: usize,
    stats: &Stats,
    treasury: &mut Treasury,
    producers: &mut SelectedProducers,
) -> Result<(), &'static str> {
    // A mixed selection trains in one kind of structure: the first in the
    // order of `StructureKind`.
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
    enqueue(&mut producer, unit, *team, stats, treasury)
}

/// Puts a unit in a structure's queue and pays for it, if the queue has
/// room and the crystals suffice.
fn enqueue(
    producer: &mut Producer,
    unit: UnitKind,
    team: Team,
    stats: &Stats,
    treasury: &mut Treasury,
) -> Result<(), &'static str> {
    if producer.queue.len() >= stats.economy.max_queue {
        return Err("The queue is full");
    }
    if !treasury.spend(team, stats.unit(unit).cost) {
        return Err("Not enough crystals");
    }
    producer.queue.push_back(unit);
    Ok(())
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
