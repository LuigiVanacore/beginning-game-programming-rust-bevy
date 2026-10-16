//! What the army does in each state, and the hovertank raids.

use bevy::prelude::*;

use super::army::{Soldier, send};
use super::{RAID_SIZE, REGROUP_RADIUS, Raider, WaveMember};
use crate::map::Grid;
use crate::orders::Order;

/// What every tactic needs: the soldiers, the places that matter, and
/// whether the army just entered its state.
pub(super) struct Field<'a> {
    pub soldiers: &'a [Soldier],
    pub threats: &'a [Vec2],
    pub rally: Vec2,
    pub target: Option<Vec2>,
    pub entered: bool,
}

impl Field<'_> {
    fn wave(&self) -> impl Iterator<Item = &Soldier> {
        self.soldiers.iter().filter(|soldier| soldier.in_wave)
    }

    fn at_home(&self) -> impl Iterator<Item = &Soldier> {
        self.soldiers.iter().filter(|soldier| soldier.at_home())
    }
}

/// Everyone who isn't fighting goes for the intruders.
pub(super) fn defend(commands: &mut Commands, grid: &Grid, field: &Field) {
    let threats = field.threats;
    let center = threats.iter().sum::<Vec2>() / threats.len().max(1) as f32;
    let free = field.soldiers.iter().filter(|soldier| !soldier.fighting());
    let order = Order::AttackMove {
        destination: center,
    };
    send(commands, grid, free, center, order);
}

/// A wave cut short by a defense joins the army at home again, and idle
/// units wandering away from the rally point go back.
pub(super) fn gather(commands: &mut Commands, grid: &Grid, field: &Field) {
    if field.entered {
        leave_wave(commands, field.wave());
    }
    let strays = field.at_home().filter(|soldier| {
        soldier.idle()
            && soldier.position.distance(field.rally) > REGROUP_RADIUS
    });
    send(commands, grid, strays, field.rally, Order::Move);
}

/// On the first tick, the army at home becomes the wave; then wave members
/// that ran out of things to do move on to the next target.
pub(super) fn attack(commands: &mut Commands, grid: &Grid, field: &Field) {
    let Some(target) = field.target else {
        return;
    };
    let attackers: Vec<&Soldier> = if field.entered {
        let at_home: Vec<&Soldier> = field.at_home().collect();
        for soldier in &at_home {
            commands.entity(soldier.entity).try_insert(WaveMember);
        }
        at_home
    } else {
        field.wave().filter(|soldier| soldier.idle()).collect()
    };
    let order = Order::AttackMove {
        destination: target,
    };
    send(commands, grid, attackers, target, order);
}

/// The wave walks back to the rally point, once.
pub(super) fn retreat(commands: &mut Commands, grid: &Grid, field: &Field) {
    if field.entered {
        leave_wave(commands, field.wave());
        send(commands, grid, field.wave(), field.rally, Order::Move);
    }
}

/// Idle hovertanks at home leave in pairs; raiders that run out of targets
/// look for the next one.
pub(super) fn raid(commands: &mut Commands, grid: &Grid, field: &Field) {
    let Some(target) = field.target else {
        return;
    };
    let idle: Vec<&Soldier> = field
        .soldiers
        .iter()
        .filter(|soldier| soldier.hovertank && soldier.idle())
        .collect();
    let fresh = idle.iter().filter(|soldier| !soldier.raider).count();
    let raiders_idle = idle.iter().any(|soldier| soldier.raider);
    if fresh < RAID_SIZE && !raiders_idle {
        return;
    }
    for soldier in &idle {
        commands.entity(soldier.entity).try_insert(Raider);
    }
    let order = Order::AttackMove {
        destination: target,
    };
    send(commands, grid, idle, target, order);
}

fn leave_wave<'a>(
    commands: &mut Commands,
    soldiers: impl Iterator<Item = &'a Soldier>,
) {
    for soldier in soldiers {
        commands.entity(soldier.entity).try_remove::<WaveMember>();
    }
}
