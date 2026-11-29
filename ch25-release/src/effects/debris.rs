//! Debris flying out of every death.

use bevy::prelude::*;

use super::EffectHandles;
use crate::combat::Died;
use crate::game_state::{GameState, InMatch};

const DEBRIS_PER_DEATH: usize = 8;
const DEBRIS_SECONDS: f32 = 0.6;

/// A piece of debris flying away from a death.
#[derive(Component)]
#[require(InMatch = DespawnOnExit(GameState::Match))]
pub(super) struct Debris {
    velocity: Vec2,
    timer: Timer,
    size: f32,
}

/// A number between 0 and 1 that looks random but depends only on its
/// inputs: enough for debris directions, without a random number crate.
pub(super) fn pseudo_random(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// Every death throws a few pieces of debris in all directions.
pub(super) fn scatter_debris(
    mut commands: Commands,
    mut deaths: MessageReader<Died>,
    handles: Res<EffectHandles>,
) {
    for death in deaths.read() {
        let seed = death.entity.index_u32();
        for piece in 0..DEBRIS_PER_DEATH {
            spawn_piece(&mut commands, &handles, death, seed, piece);
        }
    }
}

/// One piece of debris, its direction, speed and size drawn from `seed`.
fn spawn_piece(
    commands: &mut Commands,
    handles: &EffectHandles,
    death: &Died,
    seed: u32,
    piece: usize,
) {
    let angle = (piece as f32 + pseudo_random(seed + piece as u32))
        / DEBRIS_PER_DEATH as f32
        * std::f32::consts::TAU;
    let speed = 60.0 + 120.0 * pseudo_random(seed * 31 + piece as u32);
    let size =
        2.0 + death.radius * 0.15 * pseudo_random(seed * 7 + piece as u32);
    commands.spawn((
        Debris {
            velocity: Vec2::from_angle(angle) * speed,
            timer: Timer::from_seconds(DEBRIS_SECONDS, TimerMode::Once),
            size,
        },
        Mesh2d(handles.debris_mesh.clone()),
        MeshMaterial2d(handles.debris_material.clone()),
        Transform::from_translation(death.position.extend(4.5))
            .with_scale(Vec3::splat(size)),
    ));
}

/// Moves, slows, shrinks and spins the debris, and removes it in the end.
pub(super) fn move_debris(
    mut commands: Commands,
    time: Res<Time>,
    mut debris: Query<(Entity, &mut Debris, &mut Transform)>,
) {
    for (entity, mut piece, mut transform) in &mut debris {
        piece.timer.tick(time.delta());
        if piece.timer.is_finished() {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation +=
            (piece.velocity * time.delta_secs()).extend(0.0);
        // Slow down and shrink.
        piece.velocity *= 1.0 - 3.0 * time.delta_secs();
        let left = 1.0 - piece.timer.fraction();
        transform.scale = Vec3::splat(piece.size * left);
        transform.rotate_z(6.0 * time.delta_secs());
    }
}
