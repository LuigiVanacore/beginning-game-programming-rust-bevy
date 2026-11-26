//! Orders given with the mouse (move, attack, harvest, attack-move) and with
//! the card (stop, attack-move mode).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::group::send_group;
use super::markers::{ATTACK_COLOR, MOVE_COLOR, spawn_marker};
use super::{CommandMode, Order, PlayerCommand};
use crate::camera::WorldCursor;
use crate::economy::{DEPOSIT_RADIUS, Deposit, HarvestStep, Harvester};
use crate::map::{Grid, MovementLayer};
use crate::movement::Path;
use crate::selection::{Selected, unit_at};
use crate::units::{Body, Locomotion, PLAYER_TEAM, Team, Weapon};

/// A selected unit, as the orders need it: id, position, layer.
type Mover = (Entity, Vec2, MovementLayer);

/// The attack-move command starts the attack-move mode; Escape, or losing
/// the armed units from the selection, cancels it.
pub(super) fn choose_command_mode(
    keys: Res<ButtonInput<KeyCode>>,
    mut player_commands: MessageReader<PlayerCommand>,
    mut mode: ResMut<CommandMode>,
    armed: Query<(), (With<Selected>, With<Weapon>)>,
) {
    let attack_move = player_commands
        .read()
        .any(|command| *command == PlayerCommand::AttackMove);
    if keys.just_pressed(KeyCode::Escape)
        || (*mode == CommandMode::AttackMove && armed.is_empty())
    {
        *mode = CommandMode::Normal;
    } else if attack_move && !armed.is_empty() {
        *mode = CommandMode::AttackMove;
    }
}

/// What a click can give orders to, and point at: Bevy fills every field,
/// as if each were a parameter of the system.
#[derive(SystemParam)]
pub(super) struct ClickOrders<'w, 's> {
    commands: Commands<'w, 's>,
    grid: Res<'w, Grid>,
    harvesters: Query<'w, 's, &'static mut Harvester, With<Selected>>,
    targets: Query<
        'w,
        's,
        (
            Entity,
            &'static Transform,
            &'static Body,
            &'static Team,
            &'static Visibility,
        ),
    >,
    deposits: Query<'w, 's, (Entity, &'static Transform), With<Deposit>>,
}

/// Turns the clicks of the player into orders for the selected units.
pub(super) fn give_orders(
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    mut mode: ResMut<CommandMode>,
    world_cursor: Res<WorldCursor>,
    selected: Query<(Entity, &Transform, &Locomotion), With<Selected>>,
    mut orders: ClickOrders,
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
        .map(|(entity, transform, locomotion)| {
            (entity, transform.translation.truncate(), locomotion.layer)
        })
        .collect();

    match *mode {
        // The construction systems handle the clicks.
        CommandMode::Place(_) => {}
        CommandMode::AttackMove => {
            if left {
                orders.attack_move(&units, cursor);
            }
            // Either button ends the mode (right click cancels it). The
            // click is used up: selection must not see it.
            *mode = CommandMode::Normal;
            buttons.clear_just_pressed(MouseButton::Left);
            buttons.clear_just_pressed(MouseButton::Right);
        }
        CommandMode::Normal if right => orders.right_click(&units, cursor),
        CommandMode::Normal => {}
    }
}

impl ClickOrders<'_, '_> {
    /// A right click orders what the cursor points at: attack an enemy,
    /// harvest a deposit if any worker is selected, or move there.
    fn right_click(&mut self, units: &[Mover], cursor: Vec2) {
        let commands = &mut self.commands;
        if let Some(enemy) = enemy_at(&self.targets, cursor) {
            order_attack(commands, units, enemy, cursor);
        } else if let Some(deposit) = deposit_at(&self.deposits, cursor)
            && !self.harvesters.is_empty()
        {
            let harvesters = &mut self.harvesters;
            order_harvest(
                commands, &self.grid, units, harvesters, deposit, cursor,
            );
        } else {
            send_group(commands, &self.grid, units, cursor, Order::Move);
            spawn_marker(commands, cursor, MOVE_COLOR);
        }
    }

    /// Every unit walks to the cursor, fighting what it meets.
    fn attack_move(&mut self, units: &[Mover], cursor: Vec2) {
        let order = Order::AttackMove {
            destination: cursor,
        };
        send_group(&mut self.commands, &self.grid, units, cursor, order);
        spawn_marker(&mut self.commands, cursor, ATTACK_COLOR);
    }
}

/// The visible enemy under the cursor: enemies hidden by the fog can't be
/// clicked.
fn enemy_at(
    targets: &Query<(Entity, &Transform, &Body, &Team, &Visibility)>,
    cursor: Vec2,
) -> Option<Entity> {
    let enemies = targets
        .iter()
        .filter(|(.., team, visibility)| {
            **team != PLAYER_TEAM && **visibility != Visibility::Hidden
        })
        .map(|(entity, transform, body, ..)| {
            (entity, transform.translation.truncate(), body.radius)
        });
    unit_at(enemies, cursor)
}

/// The crystal deposit under the cursor.
fn deposit_at(
    deposits: &Query<(Entity, &Transform), With<Deposit>>,
    cursor: Vec2,
) -> Option<Entity> {
    let deposits = deposits.iter().map(|(entity, transform)| {
        (entity, transform.translation.truncate(), DEPOSIT_RADIUS)
    });
    unit_at(deposits, cursor)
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

/// Workers start harvesting `deposit`, the other units walk to it. A
/// worker that already carries crystals brings them home first. The
/// harvest system plans their trips.
fn order_harvest(
    commands: &mut Commands,
    grid: &Grid,
    units: &[Mover],
    harvesters: &mut Query<&mut Harvester, With<Selected>>,
    deposit: Entity,
    cursor: Vec2,
) {
    for (unit, ..) in units {
        if let Ok(mut harvester) = harvesters.get_mut(*unit) {
            harvester.step = if harvester.carrying > 0 {
                HarvestStep::ToDropOff
            } else {
                HarvestStep::ToDeposit
            };
            commands
                .entity(*unit)
                .insert(Order::Harvest(deposit))
                .remove::<Path>();
        }
    }
    let others: Vec<Mover> = units
        .iter()
        .copied()
        .filter(|(unit, ..)| !harvesters.contains(*unit))
        .collect();
    send_group(commands, grid, &others, cursor, Order::Move);
    spawn_marker(commands, cursor, MOVE_COLOR);
}

/// The stop command stops the selected units where they are.
pub(super) fn stop_units(
    mut commands: Commands,
    mut player_commands: MessageReader<PlayerCommand>,
    selected: Query<Entity, (With<Selected>, With<Locomotion>)>,
) {
    if player_commands
        .read()
        .any(|command| *command == PlayerCommand::Stop)
    {
        for unit in &selected {
            commands.entity(unit).insert(Order::Idle).remove::<Path>();
        }
    }
}
