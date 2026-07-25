//! Dustfall, chapter 16: play through an interface, with a top bar, a
//! command panel and a minimap.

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
