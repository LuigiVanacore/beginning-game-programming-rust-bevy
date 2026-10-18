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
use bevy::ui::RelativeCursorPosition;

use crate::game_state::GameState;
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

/// Marks the panels of the interface. While the cursor is over one of them it
/// doesn't point at the world: [`WorldCursor`] is `None`, so clicks on a
/// panel never select units or give orders. The panel also needs a
/// `RelativeCursorPosition`, which Bevy keeps up to date.
#[derive(Component, Default)]
#[require(RelativeCursorPosition)]
pub struct BlocksWorldInput;

/// The height, in pixels, of the interface panel at the bottom of the window.
/// The camera lets the player scroll far enough to see the south edge of the
/// map above it.
pub const BOTTOM_PANEL_HEIGHT: f32 = 202.0;

/// The height, in pixels, of the resource bar at the top of the window: the
/// north edge of the map stays visible below it.
pub const TOP_BAR_HEIGHT: f32 = 36.0;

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
                        .run_if(resource_exists::<Grid>)
                        // Behind the main menu, the map stays still.
                        .run_if(in_state(GameState::Match)),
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
    panels: Query<&RelativeCursorPosition, With<BlocksWorldInput>>,
) {
    if panels.iter().any(RelativeCursorPosition::cursor_over) {
        world_cursor.0 = None;
        return;
    }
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

/// Moves the camera so that `target` is at the center of the part of the
/// window between the two bars: the minimap and the idle worker button use
/// it. `keep_inside_map` then keeps the view on the map.
pub fn center_view_on(
    transform: &mut Transform,
    projection: &Projection,
    target: Vec2,
) {
    let shift = bars_shift(scale(projection));
    transform.translation = (target - shift).extend(transform.translation.z);
}

/// How far the middle of the part of the window between the bars is above
/// the middle of the window, in world units at `scale`.
fn bars_shift(scale: f32) -> Vec2 {
    Vec2::new(0.0, (BOTTOM_PANEL_HEIGHT - TOP_BAR_HEIGHT) / 2.0) * scale
}
