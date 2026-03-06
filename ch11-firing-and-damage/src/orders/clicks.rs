//! Orders given with the mouse (move, attack, attack-move) and with
//! the keyboard (stop, attack-move mode).

use bevy::prelude::*;

use super::group::send_group;
use super::markers::{ATTACK_COLOR, MOVE_COLOR, spawn_marker};
use super::{CommandMode, Order};
use crate::camera::WorldCursor;
use crate::map::{Grid, MovementLayer};
use crate::movement::Path;
use crate::selection::{Selected, unit_at};
use crate::units::{PLAYER_TEAM, Team, UnitKind, Weapon};

/// A selected unit, as the orders need it: id, position, layer.
type Mover = (Entity, Vec2, MovementLayer);

/// A starts an attack-move; Escape, or losing the armed units from the
/// selection, cancels it.
pub(super) fn choose_command_mode(
    keys: Res<ButtonInput<KeyCode>>,
    mut mode: ResMut<CommandMode>,
    armed: Query<(), (With<Selected>, With<Weapon>)>,
) {
    if armed.is_empty() || keys.just_pressed(KeyCode::Escape) {
        *mode = CommandMode::Normal;
    } else if keys.just_pressed(KeyCode::KeyA) {
        *mode = CommandMode::AttackMove;
    }
}

/// Turns the clicks of the player into orders for the selected units.
pub(super) fn give_orders(
    mut commands: Commands,
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    mut mode: ResMut<CommandMode>,
    world_cursor: Res<WorldCursor>,
    grid: Res<Grid>,
    selected: Query<(Entity, &Transform, &UnitKind), With<Selected>>,
    targets: Query<(Entity, &Transform, &UnitKind, &Team)>,
) {
    let Some(cursor) = world_cursor.0 else {
        return;
    };
    let left = buttons.just_pressed(MouseButton::Left);
    let right = buttons.just_pressed(MouseButton::Right);
    if selected.is_empty() || !(left || right) {
        return;
    }
    let units: Vec<Mover> = selected
        .iter()
        .map(|(entity, transform, kind)| {
            (
                entity,
                transform.translation.truncate(),
                kind.movement_layer(),
            )
        })
        .collect();

    match *mode {
        CommandMode::AttackMove => {
            if left {
                order_attack_move(&mut commands, &grid, &units, cursor);
            }
            // Either button ends the mode (right click cancels it). The
            // click is used up: selection must not see it.
            *mode = CommandMode::Normal;
            buttons.clear_just_pressed(MouseButton::Left);
            buttons.clear_just_pressed(MouseButton::Right);
        }
        CommandMode::Normal if right => {
            if let Some(enemy) = enemy_at(&targets, cursor) {
                order_attack(&mut commands, &units, enemy, cursor);
            } else {
                send_group(&mut commands, &grid, &units, cursor, Order::Move);
                spawn_marker(&mut commands, cursor, MOVE_COLOR);
            }
        }
        CommandMode::Normal => {}
    }
}

/// The enemy under the cursor.
fn enemy_at(
    targets: &Query<(Entity, &Transform, &UnitKind, &Team)>,
    cursor: Vec2,
) -> Option<Entity> {
    let enemies = targets
        .iter()
        .filter(|(_, _, _, team)| **team != PLAYER_TEAM)
        .map(|(entity, transform, kind, _)| {
            (entity, transform.translation.truncate(), kind.radius())
        });
    unit_at(enemies, cursor)
}

/// Every unit walks to the cursor, fighting what it meets.
fn order_attack_move(
    commands: &mut Commands,
    grid: &Grid,
    units: &[Mover],
    cursor: Vec2,
) {
    let order = Order::AttackMove {
        destination: cursor,
    };
    send_group(commands, grid, units, cursor, order);
    spawn_marker(commands, cursor, ATTACK_COLOR);
}

/// Every unit attacks `enemy`. The combat systems plan the chase: here we
/// only give the order.
fn order_attack(
    commands: &mut Commands,
    units: &[Mover],
    enemy: Entity,
    cursor: Vec2,
) {
    for (unit, ..) in units {
        commands
            .entity(*unit)
            .insert(Order::Attack(enemy))
            .remove::<Path>();
    }
    spawn_marker(commands, cursor, ATTACK_COLOR);
}

/// S stops the selected units where they are.
pub(super) fn stop_units(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    selected: Query<Entity, With<Selected>>,
) {
    if keys.just_pressed(KeyCode::KeyS) {
        for unit in &selected {
            commands.entity(unit).insert(Order::Idle).remove::<Path>();
        }
    }
}
