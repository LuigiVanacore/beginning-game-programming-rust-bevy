//! Dustfall, chapter 12: the game's numbers come from a data file, and each
//! team starts with a base.

use bevy::prelude::*;
use dustfall::GamePlugins;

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
        .add_plugins(GamePlugins)
        .run();
}
