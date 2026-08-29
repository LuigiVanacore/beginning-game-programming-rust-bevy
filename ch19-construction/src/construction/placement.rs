//! Placement mode: choosing a structure, and the click that lays down the
//! site and sends a worker to it.

use bevy::prelude::*;

use super::{
    Bodies, anchor_under_cursor, bodies, can_place, start_construction,
};
use crate::atlas::SpriteAtlas;
use crate::camera::WorldCursor;
use crate::economy::Treasury;
use crate::map::Grid;
use crate::movement::Path;
use crate::orders::{CommandMode, Notice, Order, PlayerCommand};
use crate::selection::Selected;
use crate::stats::Stats;
use crate::structures::{Footprint, StructureKind};
use crate::units::{PLAYER_TEAM, Team, UnitKind};

/// A build command with workers selected starts placing the structure.
pub(super) fn choose_structure(
    mut player_commands: MessageReader<PlayerCommand>,
    mut notices: MessageWriter<Notice>,
    stats: Res<Stats>,
    treasury: Res<Treasury>,
    mut mode: ResMut<CommandMode>,
    selected: Query<(&Team, Option<&UnitKind>), With<Selected>>,
) {
    for command in player_commands.read() {
        let PlayerCommand::Build(slot) = *command else {
            continue;
        };
        let Some(kind) = selected
            .iter()
            .filter(|(team, _)| **team == PLAYER_TEAM)
            .filter_map(|(_, unit)| unit)
            .find_map(|unit| stats.unit(*unit).builds.get(slot).copied())
        else {
            continue;
        };
        if treasury.crystals(PLAYER_TEAM) < stats.structure(kind).cost {
            notices.write(Notice("Not enough crystals".to_string()));
            continue;
        }
        *mode = CommandMode::Place(kind);
    }
}

/// A left click lays down the site, if it fits and the player can pay; a
/// right click cancels.
pub(super) fn place_structure(
    mut commands: Commands,
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut mode: ResMut<CommandMode>,
    world_cursor: Res<WorldCursor>,
    mut grid: ResMut<Grid>,
    stats: Res<Stats>,
    atlas: Res<SpriteAtlas>,
    mut treasury: ResMut<Treasury>,
    builders: Query<(Entity, &Transform, &UnitKind, &Team), With<Selected>>,
    units: Bodies,
) {
    let CommandMode::Place(kind) = *mode else {
        return;
    };
    let workers = selected_builders(&builders, &stats, kind);
    let Some(anchor) =
        placement_click(&mut buttons, &mut mode, &world_cursor, kind, &workers)
    else {
        return;
    };
    if !can_place(&grid, anchor, kind.size(), &bodies(&units)) {
        return; // Stay in placement mode: the player can try elsewhere.
    }
    if !treasury.spend(PLAYER_TEAM, stats.structure(kind).cost) {
        *mode = CommandMode::Normal;
        return;
    }
    let site = start_construction(
        &mut commands,
        &mut grid,
        &stats,
        &atlas,
        kind,
        PLAYER_TEAM,
        anchor,
    );
    let center = Footprint::of(kind, anchor).center();
    send_closest_worker(&mut commands, &workers, site, center);
    // Shift keeps placing more of the same structure.
    if !keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        *mode = CommandMode::Normal;
    }
}

/// The cell where the player clicked to lay down a `kind` site, if this
/// frame has such a click. The left click is used up: selection must not
/// see it. A right click, or no worker left to build, ends placement mode.
fn placement_click(
    buttons: &mut ButtonInput<MouseButton>,
    mode: &mut CommandMode,
    world_cursor: &WorldCursor,
    kind: StructureKind,
    workers: &[(Entity, Vec2)],
) -> Option<UVec2> {
    if workers.is_empty() || buttons.just_pressed(MouseButton::Right) {
        // No one left to build it, or the player cancelled.
        *mode = CommandMode::Normal;
        buttons.clear_just_pressed(MouseButton::Right);
        return None;
    }
    if !buttons.just_pressed(MouseButton::Left) {
        return None;
    }
    buttons.clear_just_pressed(MouseButton::Left);
    let cursor = world_cursor.0?;
    Some(anchor_under_cursor(cursor, kind.size()))
}

/// The selected workers of the player that can build `kind`, and where
/// they are.
fn selected_builders(
    builders: &Query<(Entity, &Transform, &UnitKind, &Team), With<Selected>>,
    stats: &Stats,
    kind: StructureKind,
) -> Vec<(Entity, Vec2)> {
    builders
        .iter()
        .filter(|(_, _, unit, team)| {
            **team == PLAYER_TEAM && stats.unit(**unit).builds.contains(&kind)
        })
        .map(|(entity, transform, ..)| {
            (entity, transform.translation.truncate())
        })
        .collect()
}

/// The closest worker goes; the others keep doing what they were doing.
fn send_closest_worker(
    commands: &mut Commands,
    workers: &[(Entity, Vec2)],
    site: Entity,
    center: Vec2,
) {
    let (worker, _) = workers
        .iter()
        .min_by(|a, b| a.1.distance(center).total_cmp(&b.1.distance(center)))
        .expect("the selection has at least one worker");
    commands
        .entity(*worker)
        .insert(Order::Build(site))
        .remove::<Path>();
}
