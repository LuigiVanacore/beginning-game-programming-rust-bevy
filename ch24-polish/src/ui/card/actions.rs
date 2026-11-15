//! What the card offers for the current selection: one [`CardAction`] per
//! slot, with its label, cost, tooltip and whether it can be used now.

use bevy::prelude::*;

use super::tooltip::{command_tooltip, structure_tooltip, unit_tooltip};
use crate::economy::Treasury;
use crate::orders::{
    CARD_SLOTS, CardAction, CardPage, CommandCard, PlayerCommand,
};
use crate::selection::Selected;
use crate::stats::Stats;
use crate::structures::{
    FinishedStructures, Producer, StructureKind, UnderConstruction,
    owns_finished,
};
use crate::units::{Locomotion, PLAYER_TEAM, Team, UnitKind, Weapon};

/// The slots of the commands that keep their place on every card, so the
/// hand learns them: Q, A, S and C.
const BUILD_SLOT: usize = 0;
const ATTACK_MOVE_SLOT: usize = 3;
const STOP_SLOT: usize = 4;
const LAST_SLOT: usize = 8;

type Slots = [Option<CardAction>; CARD_SLOTS];

/// What the card needs to know about a selected entity.
type MemberData = (
    &'static Team,
    Option<&'static UnitKind>,
    Option<&'static StructureKind>,
    Option<&'static Producer>,
    Has<Locomotion>,
    Has<Weapon>,
);

/// A selected entity, as [`MemberData`] gives it: the two flags say
/// whether it moves and whether it is armed.
type Member<'a> = (
    &'a Team,
    Option<&'a UnitKind>,
    Option<&'a StructureKind>,
    Option<&'a Producer>,
    bool,
    bool,
);

/// What decides whether a command can be used now.
struct Means<'a> {
    stats: &'a Stats,
    crystals: u32,
    owns: &'a dyn Fn(StructureKind) -> bool,
}

/// Fills the card from the selection: structures offer their units,
/// workers their structures (on the build page), mobile units their
/// orders.
pub fn fill_command_card(
    stats: Option<Res<Stats>>,
    treasury: Option<Res<Treasury>>,
    mut card: ResMut<CommandCard>,
    selected: Query<MemberData, (With<Selected>, Without<UnderConstruction>)>,
    finished: FinishedStructures,
) {
    let (Some(stats), Some(treasury)) = (stats, treasury) else {
        return;
    };
    let owns = |kind| owns_finished(&finished, PLAYER_TEAM, kind);
    let means = Means {
        stats: &stats,
        crystals: treasury.crystals(PLAYER_TEAM),
        owns: &owns,
    };
    let own: Vec<Member> = selected
        .iter()
        .filter(|(team, ..)| **team == PLAYER_TEAM)
        .collect();
    let builds = buildable(&own, &stats);
    // Nobody left to build: back to the main page.
    let page = if builds.is_some() {
        card.page
    } else {
        CardPage::Main
    };

    let mut slots = Slots::default();
    if let Some(kind) = trainer(&own) {
        training_actions(&mut slots, kind, has_queue(&own), &means);
    } else if let (Some(builds), CardPage::Build) = (builds, page) {
        build_actions(&mut slots, builds, &means);
    } else if own.iter().any(|(.., mobile, _)| *mobile) {
        let armed = own.iter().any(|(.., weapon)| *weapon);
        unit_actions(&mut slots, builds.is_some(), armed);
    }
    // Writing only when something changed keeps `is_changed` meaningful.
    card.set_if_neq(CommandCard { page, slots });
}

/// The structures the selected workers can build.
fn buildable<'a>(
    own: &[Member],
    stats: &'a Stats,
) -> Option<&'a Vec<StructureKind>> {
    own.iter()
        .filter_map(|(_, unit, ..)| *unit)
        .map(|unit| &stats.unit(*unit).builds)
        .find(|builds| !builds.is_empty())
}

/// With several kinds of producers selected, the card shows the units of
/// the first in the order of `StructureKind`, which trains them.
fn trainer(own: &[Member]) -> Option<StructureKind> {
    own.iter()
        .filter(|(_, _, _, producer, ..)| producer.is_some())
        .filter_map(|(_, _, kind, ..)| kind.copied())
        .min()
}

fn has_queue(own: &[Member]) -> bool {
    own.iter().any(|(_, _, _, producer, ..)| {
        producer.is_some_and(|producer| !producer.queue.is_empty())
    })
}

/// The units a structure trains, and Cancel.
fn training_actions(
    slots: &mut Slots,
    kind: StructureKind,
    queued: bool,
    means: &Means,
) {
    let produces = &means.stats.structure(kind).produces;
    for (index, unit) in produces.iter().enumerate().take(LAST_SLOT) {
        slots[index] = Some(train_action(index, *unit, means));
    }
    slots[LAST_SLOT] = Some(free_action(
        PlayerCommand::CancelTraining,
        "Cancel",
        LAST_SLOT,
        "Removes the last unit of the longest queue, and gives its \
         crystals back.",
        queued,
    ));
}

fn train_action(index: usize, unit: UnitKind, means: &Means) -> CardAction {
    let unit_stats = means.stats.unit(unit);
    let missing = unit_stats.requires.filter(|kind| !(means.owns)(*kind));
    CardAction {
        command: PlayerCommand::Train(index),
        label: unit.name().to_string(),
        cost: Some(unit_stats.cost),
        tooltip: unit_tooltip(index, unit, unit_stats, missing),
        enabled: missing.is_none() && means.crystals >= unit_stats.cost,
    }
}

/// The structures the workers can build, and Back.
fn build_actions(slots: &mut Slots, builds: &[StructureKind], means: &Means) {
    for (index, structure) in builds.iter().enumerate().take(LAST_SLOT) {
        let structure_stats = means.stats.structure(*structure);
        slots[index] = Some(CardAction {
            command: PlayerCommand::Build(index),
            label: structure.name().to_string(),
            cost: Some(structure_stats.cost),
            tooltip: structure_tooltip(index, *structure, structure_stats),
            enabled: means.crystals >= structure_stats.cost,
        });
    }
    slots[LAST_SLOT] = Some(free_action(
        PlayerCommand::Back,
        "Back",
        LAST_SLOT,
        "The workers' main commands. Escape does the same.",
        true,
    ));
}

/// The orders of mobile units: Build for workers, Attack-move for armed
/// units, and Stop for all.
fn unit_actions(slots: &mut Slots, builders: bool, armed: bool) {
    if builders {
        slots[BUILD_SLOT] = Some(free_action(
            PlayerCommand::OpenBuildPage,
            "Build",
            BUILD_SLOT,
            "Choose a structure for the selected workers to build.",
            true,
        ));
    }
    if armed {
        slots[ATTACK_MOVE_SLOT] = Some(free_action(
            PlayerCommand::AttackMove,
            "Attack-move",
            ATTACK_MOVE_SLOT,
            "Then left click a destination: the units walk there and fight \
             every enemy they meet.",
            true,
        ));
    }
    slots[STOP_SLOT] = Some(free_action(
        PlayerCommand::Stop,
        "Stop",
        STOP_SLOT,
        "The units stop where they are.",
        true,
    ));
}

/// A command that costs nothing, with a tooltip like "Stop [S]" and a
/// description.
fn free_action(
    command: PlayerCommand,
    label: &str,
    slot: usize,
    description: &str,
    enabled: bool,
) -> CardAction {
    CardAction {
        command,
        label: label.to_string(),
        cost: None,
        tooltip: command_tooltip(label, slot, description),
        enabled,
    }
}
