//! Dustfall, chapter 23: a main menu, a pause screen, and matches that
//! end in victory or defeat.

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
