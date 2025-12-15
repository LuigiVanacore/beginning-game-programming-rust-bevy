//! Dustfall, chapter 3: a window, a camera, and one tank on the screen.
//!
//! Everything is in this one file on purpose: the chapter introduces the
//! parts of a Bevy program (the `App`, plugins, systems, entities and
//! components) before the game grows.

use bevy::prelude::*;

/// The tank's picture, relative to the `assets` folder.
const TANK_PATH: &str = "PNG/Default size/Unit/scifiUnit_09.png";

fn main() {
    App::new()
        // DefaultPlugins brings everything a game needs: a window, input,
        // asset loading, rendering, audio, time...
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Dustfall".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        // Startup systems run once, before the first frame.
        .add_systems(Startup, (spawn_camera, spawn_tank))
        .run();
}

/// Without a camera, nothing is drawn.
fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// Spawns an entity with two components: what it looks like (`Sprite`) and
/// where it is (`Transform`). `AssetServer::load` returns a handle at once
/// and loads the file in the background; Bevy draws the sprite as soon as
/// the image is ready.
fn spawn_tank(mut commands: Commands, asset_server: Res<AssetServer>) {
    let image: Handle<Image> = asset_server.load(TANK_PATH);
    commands.spawn((
        Sprite::from_image(image),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}
