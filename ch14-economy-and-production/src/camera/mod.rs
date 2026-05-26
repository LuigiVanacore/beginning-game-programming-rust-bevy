//! The RTS camera: a top-down view that scrolls with the arrow keys, with the
//! mouse at the edge of the screen or by dragging with the middle button,
//! and zooms with the mouse wheel towards the cursor. It never leaves the
//! map.
//!
//! [`controls`] moves the camera; the math lives in small pure functions in
//! [`math`], apart from the systems that use them.

mod controls;
mod math;

use bevy::prelude::*;

use crate::map::{Grid, MapData};
use math::cursor_to_world;

/// Marks the camera that shows the game world.
#[derive(Component)]
pub struct RtsCamera;

/// The world position under the mouse cursor, or `None` when the cursor is
/// outside the window. Updated after the camera moves, so systems that run
/// after [`CameraSystems`] see where the cursor points on this frame.
#[derive(Resource, Default, Debug)]
pub struct WorldCursor(pub Option<Vec2>);

/// The systems that move the camera. Systems that need the final camera
/// position of the frame run after this set.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct CameraSystems;

/// The camera and the player's controls for it.
pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldCursor>()
            .add_systems(Startup, spawn_camera)
            .add_systems(
                Update,
                (
                    focus_on_start.run_if(resource_added::<Grid>),
                    (
                        controls::pan_with_keyboard,
                        controls::pan_at_screen_edge,
                        controls::pan_with_mouse_drag,
                        controls::zoom_with_wheel,
                        controls::keep_inside_map,
                    )
                        .chain()
                        .run_if(resource_exists::<Grid>),
                    track_cursor,
                )
                    .chain()
                    .in_set(CameraSystems),
            );
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        RtsCamera,
        Camera2d,
        // Multisample anti-aliasing smooths the edges of shapes, which flat
        // sprites don't need. Worse, on the pixels along a sprite's border it
        // computes the color at a point slightly *outside* the sprite, which
        // samples the neighboring cell of the atlas and draws thin lines
        // between map tiles. So we turn it off.
        Msaa::Off,
    ));
}

/// Shows the base of the human player (player 1) when the map is ready.
fn focus_on_start(
    map: Res<MapData>,
    grid: Res<Grid>,
    mut camera: Single<&mut Transform, With<RtsCamera>>,
) {
    let start = grid.cell_center(map.starts[0]);
    camera.translation = start.extend(camera.translation.z);
}

fn track_cursor(
    window: Single<&Window>,
    camera: Single<(&Transform, &Projection), With<RtsCamera>>,
    mut world_cursor: ResMut<WorldCursor>,
) {
    let (transform, projection) = *camera;
    world_cursor.0 = window.cursor_position().map(|cursor| {
        cursor_to_world(
            cursor,
            window.size(),
            transform.translation.truncate(),
            scale(projection),
        )
    });
}

/// The zoom of a camera: how many world units one screen pixel shows.
pub fn scale(projection: &Projection) -> f32 {
    match projection {
        Projection::Orthographic(orthographic) => orthographic.scale,
        _ => 1.0,
    }
}
