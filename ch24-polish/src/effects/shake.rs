//! The camera shake when a structure blows up.

use bevy::prelude::*;

use crate::camera::{self, RtsCamera};
use crate::combat::Died;

/// Structures are big: their death shakes the camera.
const SHAKE_RADIUS: f32 = 40.0;
/// The largest shake, in screen pixels.
const MAX_SHAKE: f32 = 10.0;

/// How much the camera is shaking, from 0 to 1. It decays over time.
#[derive(Resource, Default)]
pub(super) struct Shake {
    trauma: f32,
    /// The offset applied this frame, removed before the camera moves next.
    offset: Vec2,
}

/// The death of something big adds trauma.
pub(super) fn shake_on_big_deaths(
    mut deaths: MessageReader<Died>,
    mut shake: ResMut<Shake>,
) {
    for death in deaths.read() {
        if death.radius >= SHAKE_RADIUS {
            shake.trauma = (shake.trauma + 0.6).min(1.0);
        }
    }
}

/// Takes last frame's shake out of the camera position, so the camera
/// systems work on the real position.
pub(super) fn remove_shake(
    mut shake: ResMut<Shake>,
    mut camera: Single<&mut Transform, With<RtsCamera>>,
) {
    let offset = std::mem::take(&mut shake.offset);
    camera.translation -= offset.extend(0.0);
}

/// A match ends with time paused, so its trauma would never decay: the
/// next match starts still.
pub(super) fn stop_shake(mut shake: ResMut<Shake>) {
    shake.trauma = 0.0;
}

/// Adds a shake on top of the final camera position. The strength is
/// trauma squared: small shakes stay subtle, big ones are big.
pub(super) fn apply_shake(
    time: Res<Time>,
    mut shake: ResMut<Shake>,
    camera: Single<(&mut Transform, &Projection), With<RtsCamera>>,
) {
    if shake.trauma <= 0.0 {
        return;
    }
    let (mut transform, projection) = camera.into_inner();
    let scale = camera::scale(projection);
    let t = time.elapsed_secs() * 40.0;
    let wobble =
        Vec2::new(t.sin() + (t * 1.7).sin(), (t * 1.3).cos() + (t * 2.1).sin())
            / 2.0;
    let offset = wobble * MAX_SHAKE * scale * shake.trauma * shake.trauma;
    transform.translation += offset.extend(0.0);
    shake.offset = offset;
    shake.trauma = (shake.trauma - time.delta_secs() * 1.5).max(0.0);
}
