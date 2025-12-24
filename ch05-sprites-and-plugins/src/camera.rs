//! The camera: it shows the part of the world around the tank.

use bevy::prelude::*;

use crate::tank::Speed;

/// Without a camera, nothing is drawn.
pub fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// Keeps the camera centered on the tank.
///
/// Both parameters ask for a `Transform`, one of them mutably. The filters
/// prove to Bevy that they never point at the same entity: the tank has a
/// `Speed` and no camera, the camera has a `Camera2d`.
pub fn follow_tank(
    tank: Single<&Transform, (With<Speed>, Without<Camera2d>)>,
    mut camera: Single<&mut Transform, With<Camera2d>>,
) {
    camera.translation.x = tank.translation.x;
    camera.translation.y = tank.translation.y;
}
