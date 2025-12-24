//! Dustfall, chapter 4: a field of ground and a tank that drives around with
//! the arrow keys, followed by the camera.
//!
//! The program has one module per kind of entity: the camera, the ground and
//! the tank. Chapter 5 turns them into a library of plugins.

mod camera;
mod ground;
mod tank;

use bevy::prelude::*;
use camera::{follow_tank, spawn_camera};
use ground::spawn_ground;
use tank::{drive_tank, spawn_tank};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Dustfall".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        // Startup systems run once, before the first frame...
        .add_systems(Startup, (spawn_camera, spawn_ground, spawn_tank))
        // ...Update systems run on every frame: first the tank moves, then
        // the camera catches up with it.
        .add_systems(Update, (drive_tank, follow_tank).chain())
        .run();
}
