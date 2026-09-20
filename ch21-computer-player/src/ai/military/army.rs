//! What the army system sees of the AI's units and of the enemy, and the
//! way it sends groups of soldiers.

use bevy::prelude::*;

use super::{DEFENSE_RADIUS, REGROUP_RADIUS, Raider, Situation, WaveMember};
use crate::map::{Grid, MovementLayer};
use crate::orders::{Order, send_group};
use crate::structures::{Footprint, StructureKind};
use crate::units::{Locomotion, SupplyCost, Team, UnitKind, Weapon};

/// The AI's armed units, as the query gives them.
pub(super) type Fighters<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Transform,
        &'static Team,
        &'static Locomotion,
        &'static Order,
        &'static SupplyCost,
        &'static UnitKind,
        Has<WaveMember>,
        Has<Raider>,
    ),
    With<Weapon>,
>;

pub(super) type Structures<'w, 's> = Query<
    'w,
    's,
    (
        &'static Transform,
        &'static Team,
        &'static StructureKind,
        &'static Footprint,
    ),
>;

/// One of the AI's fighting units, as the army system sees it.
#[derive(Clone, Copy)]
pub(super) struct Soldier {
    pub entity: Entity,
    pub position: Vec2,
    pub layer: MovementLayer,
    pub order: Order,
    pub supply: u32,
    pub hovertank: bool,
    pub in_wave: bool,
    pub raider: bool,
}

impl Soldier {
    /// Hovertanks raid on their own; the rest of the army stays home until
    /// it leaves with a wave.
    pub fn at_home(&self) -> bool {
        !self.in_wave && !self.raider && !self.hovertank
    }

    pub fn idle(&self) -> bool {
        self.order == Order::Idle
    }

    pub fn fighting(&self) -> bool {
        matches!(self.order, Order::AttackMove { .. } | Order::Attack(_))
    }
}

/// The soldiers of `team`.
pub(super) fn soldiers_of(fighters: &Fighters, team: Team) -> Vec<Soldier> {
    fighters
        .iter()
        .filter(|(_, _, owner, ..)| **owner == team)
        .map(
            |(
                entity,
                transform,
                _,
                locomotion,
                order,
                supply,
                kind,
                wave,
                raider,
            )| {
                Soldier {
                    entity,
                    position: transform.translation.truncate(),
                    layer: locomotion.layer,
                    order: *order,
                    supply: supply.0,
                    hovertank: *kind == UnitKind::Hovertank,
                    in_wave: wave,
                    raider,
                }
            },
        )
        .collect()
}

/// Where the enemy units near the base are.
pub(super) fn threats(
    mobile: &Query<(&Transform, &Team), With<Locomotion>>,
    team: Team,
    home: Vec2,
) -> Vec<Vec2> {
    mobile
        .iter()
        .map(|(transform, owner)| (transform.translation.truncate(), *owner))
        .filter(|(position, owner)| {
            *owner != team && position.distance(home) < DEFENSE_RADIUS
        })
        .map(|(position, _)| position)
        .collect()
}

/// What to attack: the enemy structure closest to home.
pub(super) fn attack_target(
    structures: &Structures,
    team: Team,
    home: Vec2,
) -> Option<Vec2> {
    structures
        .iter()
        .filter(|(_, owner, ..)| **owner != team)
        .map(|(transform, ..)| transform.translation.truncate())
        .min_by(|a, b| a.distance(home).total_cmp(&b.distance(home)))
}

/// What the state machine needs to know about the army.
pub(super) fn observe(
    soldiers: &[Soldier],
    threats: &[Vec2],
    rally: Vec2,
    wave_threshold: u32,
    state_time: f32,
) -> Situation {
    let at_home = || soldiers.iter().filter(|soldier| soldier.at_home());
    let wave = || soldiers.iter().filter(|soldier| soldier.in_wave);
    Situation {
        army_supply: at_home().map(|soldier| soldier.supply).sum(),
        army_units: at_home().count(),
        wave_threshold,
        enemies_at_base: !threats.is_empty(),
        wave_alive: wave().count(),
        regrouped: at_home()
            .chain(wave())
            .all(|soldier| soldier.position.distance(rally) < REGROUP_RADIUS),
        state_time,
    }
}

/// Sends soldiers in a group, with one order.
pub(super) fn send<'a>(
    commands: &mut Commands,
    grid: &Grid,
    soldiers: impl IntoIterator<Item = &'a Soldier>,
    target: Vec2,
    order: Order,
) {
    let group: Vec<(Entity, Vec2, MovementLayer)> = soldiers
        .into_iter()
        .map(|soldier| (soldier.entity, soldier.position, soldier.layer))
        .collect();
    send_group(commands, grid, &group, target, order);
}
