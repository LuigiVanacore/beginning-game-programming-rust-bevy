//! Dustfall: a small real-time strategy game. The whole game lives in the
//! library (`GamePlugins`); this binary only opens the window.

// On Windows, release builds start without the extra console window.
// Debug builds keep it, because that is where the logs go.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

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
