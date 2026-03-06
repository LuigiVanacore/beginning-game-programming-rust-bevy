//! Dustfall, chapter 10: units take orders, and armed units choose targets
//! and chase them into range.

use bevy::prelude::*;
use dustfall::atlas::AtlasPlugin;
use dustfall::camera::CameraPlugin;
use dustfall::combat::CombatPlugin;
use dustfall::map::MapPlugin;
use dustfall::movement::MovementPlugin;
use dustfall::orders::OrdersPlugin;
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
            OrdersPlugin,
            MovementPlugin,
            CombatPlugin,
        ))
        .run();
}
