//! Dustfall, chapter 7: explore the map with an RTS camera.

use bevy::prelude::*;
use dustfall::atlas::AtlasPlugin;
use dustfall::camera::CameraPlugin;
use dustfall::map::MapPlugin;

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
        .add_plugins((AtlasPlugin, MapPlugin, CameraPlugin))
        .run();
}
