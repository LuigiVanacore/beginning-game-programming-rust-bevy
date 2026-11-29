//! Projectiles and explosions, drawn with simple shapes made in code: the
//! art pack has none.

use bevy::prelude::*;

use super::Hit;
use crate::game_state::{GameState, InMatch};
use crate::units::{WeaponKind, WeaponStats};

/// Projectiles fly above the units, explosions above everything else.
const PROJECTILE_Z: f32 = 4.0;
const EXPLOSION_Z: f32 = 5.0;

const EXPLOSION_SECONDS: f32 = 0.35;
const EXPLOSION_COLOR: Color = Color::srgb(1.0, 0.75, 0.3);

/// A shot in flight. It follows its target, so it always hits; if the
/// target dies first, the shot lands where the target was.
#[derive(Component)]
#[require(InMatch = DespawnOnExit(GameState::Match))]
pub struct Projectile {
    target: Entity,
    aim: Vec2,
    damage: f32,
    weapon: WeaponKind,
}

/// A flash that grows and fades out.
#[derive(Component)]
#[require(InMatch = DespawnOnExit(GameState::Match))]
pub struct Explosion {
    timer: Timer,
    radius: f32,
}

/// The meshes and materials of the effects, made once and shared.
#[derive(Resource)]
pub struct EffectAssets {
    /// A circle of radius 1, scaled for every shape.
    circle: Handle<Mesh>,
    bullet: Handle<ColorMaterial>,
    rocket: Handle<ColorMaterial>,
    shell: Handle<ColorMaterial>,
    plasma: Handle<ColorMaterial>,
}

impl FromWorld for EffectAssets {
    fn from_world(world: &mut World) -> Self {
        let circle = world.resource_mut::<Assets<Mesh>>().add(Circle::new(1.0));
        let mut materials = world.resource_mut::<Assets<ColorMaterial>>();
        EffectAssets {
            circle,
            bullet: materials.add(Color::srgb(1.0, 0.95, 0.5)),
            rocket: materials.add(Color::srgb(1.0, 0.5, 0.1)),
            shell: materials.add(Color::srgb(0.25, 0.25, 0.25)),
            plasma: materials.add(Color::srgb(0.4, 0.9, 1.0)),
        }
    }
}

/// Speed in world units per second, and size, of each kind of shot.
fn projectile_look(weapon: WeaponKind) -> (f32, f32) {
    match weapon {
        WeaponKind::Bullet => (700.0, 2.5),
        WeaponKind::Rocket => (380.0, 4.5),
        WeaponKind::Shell => (520.0, 4.0),
        WeaponKind::Plasma => (560.0, 4.0),
    }
}

/// Fires a projectile of `weapon` from `from` at `target`.
pub fn spawn_projectile(
    commands: &mut Commands,
    assets: &EffectAssets,
    from: Vec2,
    target: Entity,
    weapon: WeaponStats,
) {
    let material = match weapon.kind {
        WeaponKind::Bullet => &assets.bullet,
        WeaponKind::Rocket => &assets.rocket,
        WeaponKind::Shell => &assets.shell,
        WeaponKind::Plasma => &assets.plasma,
    };
    let (_, size) = projectile_look(weapon.kind);
    commands.spawn((
        Projectile {
            target,
            aim: from,
            damage: weapon.damage,
            weapon: weapon.kind,
        },
        Mesh2d(assets.circle.clone()),
        MeshMaterial2d(material.clone()),
        Transform::from_translation(from.extend(PROJECTILE_Z))
            .with_scale(Vec3::splat(size)),
    ));
}

/// Moves projectiles towards their target; on arrival, a projectile sends a
/// [`Hit`] and disappears.
pub fn move_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<EffectAssets>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut hits: MessageWriter<Hit>,
    mut projectiles: Query<(Entity, &mut Transform, &mut Projectile)>,
    targets: Query<&Transform, Without<Projectile>>,
) {
    for (entity, mut transform, mut projectile) in &mut projectiles {
        let target_alive = if let Ok(target) = targets.get(projectile.target) {
            projectile.aim = target.translation.truncate();
            true
        } else {
            false
        };
        let (speed, _) = projectile_look(projectile.weapon);
        let position = transform.translation.truncate();
        let to_aim = projectile.aim - position;
        let step = speed * time.delta_secs();

        if to_aim.length() > step {
            transform.translation += (to_aim.normalize() * step).extend(0.0);
            continue;
        }
        if target_alive {
            hits.write(Hit {
                target: projectile.target,
                damage: projectile.damage,
                weapon: projectile.weapon,
            });
        }
        commands.entity(entity).despawn();
        let impact = match projectile.weapon {
            WeaponKind::Bullet => 4.0,
            _ => 12.0,
        };
        spawn_explosion(
            &mut commands,
            &assets,
            &mut materials,
            projectile.aim,
            impact,
        );
    }
}

/// Every explosion has its own material, because each one fades on its own
/// schedule. When the explosion is despawned its handle is dropped, and Bevy
/// frees the material.
pub fn spawn_explosion(
    commands: &mut Commands,
    assets: &EffectAssets,
    materials: &mut Assets<ColorMaterial>,
    position: Vec2,
    radius: f32,
) {
    commands.spawn((
        Explosion {
            timer: Timer::from_seconds(EXPLOSION_SECONDS, TimerMode::Once),
            radius,
        },
        Mesh2d(assets.circle.clone()),
        MeshMaterial2d(materials.add(EXPLOSION_COLOR)),
        Transform::from_translation(position.extend(EXPLOSION_Z))
            .with_scale(Vec3::splat(radius * 0.3)),
    ));
}

/// Grows and fades explosions, and despawns them at the end.
pub fn animate_explosions(
    mut commands: Commands,
    time: Res<Time>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut explosions: Query<(
        Entity,
        &mut Explosion,
        &mut Transform,
        &MeshMaterial2d<ColorMaterial>,
    )>,
) {
    for (entity, mut explosion, mut transform, material) in &mut explosions {
        explosion.timer.tick(time.delta());
        if explosion.timer.is_finished() {
            commands.entity(entity).despawn();
            continue;
        }
        let progress = explosion.timer.fraction();
        transform.scale =
            Vec3::splat(explosion.radius * (0.3 + 0.7 * progress));
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.color = EXPLOSION_COLOR.with_alpha(1.0 - progress);
        }
    }
}
