//! Damage and death: hits lower health through armor, and the dead are
//! removed with an explosion.

use bevy::prelude::*;

use super::effects::{EffectAssets, spawn_explosion};
use super::{Died, Hit};
use crate::units::{Armor, ArmorClass, Body, Health, WeaponKind};

/// How much of a weapon's damage gets through an armor. The numbers make
/// every unit strong against something and weak against something else.
fn damage_multiplier(weapon: WeaponKind, armor: ArmorClass) -> f32 {
    use ArmorClass::*;
    use WeaponKind::*;
    match (weapon, armor) {
        // Bullets: good against soldiers, useless against armor.
        (Bullet, Infantry) => 1.0,
        (Bullet, LightVehicle) => 0.6,
        (Bullet, HeavyVehicle) => 0.3,
        // Rockets: made for vehicles, and slow to hit a running soldier.
        (Rocket, Infantry) => 0.4,
        (Rocket, LightVehicle) => 1.5,
        (Rocket, HeavyVehicle) => 2.0,
        // Tank shells: they shred infantry and light vehicles.
        (Shell, Infantry) => 1.5,
        (Shell, LightVehicle) => 1.2,
        (Shell, HeavyVehicle) => 0.8,
        (Bullet, Structure) => 0.3,
        (Rocket, Structure) => 1.0,
        (Shell, Structure) => 1.0,
        // Plasma: a bit of everything, and it melts buildings.
        (Plasma, Infantry) => 0.8,
        (Plasma, LightVehicle) => 1.0,
        (Plasma, HeavyVehicle) => 0.8,
        (Plasma, Structure) => 2.0,
    }
}

/// Applies the hits of this frame, and reports the units they kill.
pub(super) fn apply_hits(
    mut hits: MessageReader<Hit>,
    mut deaths: MessageWriter<Died>,
    mut units: Query<(&mut Health, &Armor, &Body, &Transform)>,
) {
    for hit in hits.read() {
        let Ok((mut health, armor, body, transform)) =
            units.get_mut(hit.target)
        else {
            continue; // Already gone.
        };
        if health.current == 0 {
            continue; // Already died this frame: report it only once.
        }
        let damage = hit.damage * damage_multiplier(hit.weapon, armor.0);
        // Every hit does at least one point of damage.
        let damage = (damage.round() as u32).max(1);
        health.current = health.current.saturating_sub(damage);
        if health.current == 0 {
            deaths.write(Died {
                entity: hit.target,
                position: transform.translation.truncate(),
                radius: body.radius,
            });
        }
    }
}

/// Despawns the dead, each with an explosion.
pub(super) fn remove_dead(
    mut commands: Commands,
    mut deaths: MessageReader<Died>,
    assets: Res<EffectAssets>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    for death in deaths.read() {
        commands.entity(death.entity).try_despawn();
        spawn_explosion(
            &mut commands,
            &assets,
            &mut materials,
            death.position,
            death.radius * 1.6,
        );
    }
}
