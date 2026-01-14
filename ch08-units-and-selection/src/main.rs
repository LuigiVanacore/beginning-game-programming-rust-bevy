//! Dustfall, chapter 8: two armies on the map, and selecting your own units.

use bevy::prelude::*;
use dustfall::atlas::AtlasPlugin;
use dustfall::camera::CameraPlugin;
use dustfall::map::MapPlugin;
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
        ))
        .run();
}
