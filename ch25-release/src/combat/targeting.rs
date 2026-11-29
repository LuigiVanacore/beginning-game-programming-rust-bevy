//! Choosing what to shoot at: the order's enemy, or the nearest enemy in
//! reach, and finishing orders that are done.

use std::collections::HashMap;

use bevy::prelude::*;

use super::{NOTICE_DISTANCE, Target, gap};
use crate::TILE_SIZE;
use crate::movement::Path;
use crate::orders::Order;
use crate::spatial::SpatialHash;
use crate::structures::UnderConstruction;
use crate::units::{Body, Locomotion, Team, Weapon};

/// A body that can be shot at: id, position, team, radius.
type Candidate = (Entity, Vec2, Team, f32);

/// Every body of this frame, with two ways to find them quickly: by
/// entity, and by position. Without them every fighter would scan every
/// body, twice.
struct Bodies {
    list: Vec<Candidate>,
    index: HashMap<Entity, usize>,
    hash: SpatialHash,
    largest: f32,
}

impl Bodies {
    fn new(list: Vec<Candidate>) -> Self {
        let index = list
            .iter()
            .enumerate()
            .map(|(i, &(entity, ..))| (entity, i))
            .collect();
        let hash = SpatialHash::new(
            4.0 * TILE_SIZE,
            list.iter().map(|&(_, at, ..)| at),
        );
        let largest =
            list.iter().map(|&(.., radius)| radius).fold(0.0, f32::max);
        Bodies {
            list,
            index,
            hash,
            largest,
        }
    }

    /// The body of `entity`, if it is still alive.
    fn alive(&self, entity: Entity) -> Option<Candidate> {
        self.index.get(&entity).map(|&i| self.list[i])
    }

    /// The bodies that may be within `reach` of `position`.
    fn near(
        &self,
        position: Vec2,
        reach: f32,
    ) -> impl Iterator<Item = Candidate> + '_ {
        self.hash
            .near(position, reach + self.largest)
            .map(|i| self.list[i])
    }
}

/// The closest enemy of `team` within `reach` of `position`. Candidates are
/// `(id, position, team, radius)`.
pub(super) fn nearest_enemy<T>(
    position: Vec2,
    team: Team,
    reach: f32,
    candidates: impl IntoIterator<Item = (T, Vec2, Team, f32)>,
) -> Option<T> {
    candidates
        .into_iter()
        .filter(|(_, _, other_team, _)| *other_team != team)
        .map(|(id, other, _, radius)| (id, gap(position, other, radius)))
        .filter(|&(_, gap)| gap <= reach)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

/// Orders that are complete go back to idle. Unarmed units can't fight, so
/// an attack-move is just a move for them, and an attack order does nothing.
pub(super) fn finish_orders(
    mut units: Query<(&mut Order, Has<Path>, Has<Target>, Has<Weapon>)>,
) {
    for (mut order, moving, fighting, armed) in &mut units {
        let done = match *order {
            Order::Move | Order::AttackMove { .. } => !moving && !fighting,
            Order::Attack(_) => !armed,
            // Harvesting ends when the harvest system runs out of deposits.
            Order::Idle | Order::Harvest(_) | Order::Build(_) => false,
        };
        if done {
            *order = Order::Idle;
        }
    }
}

/// Gives every armed unit the target its order calls for, or none.
pub(super) fn choose_targets(
    mut commands: Commands,
    mut fighters: Query<
        (
            Entity,
            &Transform,
            &Team,
            &Weapon,
            &mut Order,
            Option<&Target>,
            Has<Locomotion>,
        ),
        Without<UnderConstruction>,
    >,
    everyone: Query<(Entity, &Transform, &Team, &Body)>,
) {
    let bodies = Bodies::new(
        everyone
            .iter()
            .map(|(entity, transform, team, body)| {
                (entity, transform.translation.truncate(), *team, body.radius)
            })
            .collect(),
    );
    for (entity, transform, team, weapon, mut order, current, mobile) in
        &mut fighters
    {
        let position = transform.translation.truncate();
        let target = match *order {
            Order::Move | Order::Harvest(_) | Order::Build(_) => None,
            Order::Attack(enemy) => {
                let alive = bodies.alive(enemy).map(|(entity, ..)| entity);
                if alive.is_none() {
                    *order = Order::Idle;
                }
                alive
            }
            Order::Idle | Order::AttackMove { .. } => {
                // Units walk up to enemies they notice; turrets can't.
                let notice = if mobile { NOTICE_DISTANCE } else { 0.0 };
                let reach = weapon.stats.range + notice;
                let current = current.map(|target| target.0);
                enemy_in_reach(&bodies, position, *team, reach, current)
            }
        };
        set_target(&mut commands, entity, target, current);
    }
}

/// The current target while it stays close: switching every time another
/// enemy gets nearer wastes shots. Otherwise the nearest enemy in reach.
fn enemy_in_reach(
    bodies: &Bodies,
    position: Vec2,
    team: Team,
    reach: f32,
    current: Option<Entity>,
) -> Option<Entity> {
    let keep = current
        .and_then(|target| bodies.alive(target))
        .filter(|&(_, at, _, radius)| gap(position, at, radius) <= reach);
    keep.map(|(entity, ..)| entity).or_else(|| {
        nearest_enemy(position, team, reach, bodies.near(position, reach))
    })
}

/// Inserts or removes the [`Target`] component, only on a change.
fn set_target(
    commands: &mut Commands,
    entity: Entity,
    target: Option<Entity>,
    current: Option<&Target>,
) {
    match (target, current) {
        (Some(target), Some(current)) if current.0 == target => {}
        (Some(target), _) => {
            commands.entity(entity).insert(Target(target));
        }
        (None, Some(_)) => {
            commands.entity(entity).remove::<Target>();
        }
        (None, None) => {}
    }
}
