//! Dustfall, chapter 6: read the map and draw the whole map.

use bevy::prelude::*;
use dustfall::atlas::AtlasPlugin;
use dustfall::map::{Grid, MapPlugin};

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
        .add_plugins((AtlasPlugin, MapPlugin))
        .add_systems(Startup, spawn_camera)
        .add_systems(Update, frame_map.run_if(resource_added::<Grid>))
        .run();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// Centers the camera on the map and zooms out until all of it is visible.
/// Runs once, on the frame the map becomes available. (A real RTS camera
/// comes in the next chapter.)
fn frame_map(
    grid: Res<Grid>,
    window: Single<&Window>,
    camera: Single<(&mut Transform, &mut Projection), With<Camera2d>>,
) {
    let (mut transform, mut projection) = camera.into_inner();
    let map_size = grid.world_size();
    transform.translation = (map_size / 2.0).extend(transform.translation.z);

    if let Projection::Orthographic(orthographic) = &mut *projection {
        // The scale is how many world units one pixel of the window shows.
        let window_size = window.size();
        let scale = (map_size / window_size).max_element();
        orthographic.scale = scale * 1.02; // A small margin around the map.
    }
}
