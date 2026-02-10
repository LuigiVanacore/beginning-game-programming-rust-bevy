//! Dustfall, chapter 9: select your units and move them around the map.

use bevy::prelude::*;
use dustfall::atlas::AtlasPlugin;
use dustfall::camera::CameraPlugin;
use dustfall::map::MapPlugin;
use dustfall::movement::MovementPlugin;
use dustfall::selection::SelectionPlugin;
use dustfall::units::UnitsPlugin;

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
        .add_plugins((
            AtlasPlugin,
            MapPlugin,
            CameraPlugin,
            UnitsPlugin,
            SelectionPlugin,
            MovementPlugin,
        ))
        .run();
}
