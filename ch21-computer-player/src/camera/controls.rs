//! The player's controls: arrow keys, the screen edge, middle-button drag
//! and the wheel. `keep_inside_map` runs last and keeps the view on the map.

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;

use super::math::{clamp_to_map, cursor_to_world, edge_direction, zoom_around};
use super::{
    BOTTOM_PANEL_HEIGHT, RtsCamera, TOP_BAR_HEIGHT, bars_shift, scale,
};
use crate::map::Grid;

/// Scrolling speed, in screen pixels per second. Measuring it on the screen
/// instead of the world makes it feel the same at every zoom level.
const PAN_SPEED: f32 = 1200.0;

/// How close to the edge of the window, in pixels, the cursor must be to
/// scroll the view.
const EDGE_SCROLL_MARGIN: f32 = 12.0;

/// Zoom limits, as world units per screen pixel. At 0.5 one texture pixel
/// fills one screen pixel: zooming further in would only blur the art.
const MIN_SCALE: f32 = 0.5;
const MAX_SCALE: f32 = 3.0;

/// How much one notch of the mouse wheel zooms.
const ZOOM_STEP: f32 = 1.15;

/// Touchpads and some mice report scrolling in pixels instead of notches;
/// this many pixels count as one notch.
const PIXELS_PER_NOTCH: f32 = 50.0;

/// Scrolls the camera in `direction` for one frame of `seconds`.
fn pan(
    transform: &mut Transform,
    projection: &Projection,
    direction: Vec2,
    seconds: f32,
) {
    // Normalizing keeps diagonals as fast as straight lines.
    let step =
        direction.normalize_or_zero() * PAN_SPEED * scale(projection) * seconds;
    transform.translation += step.extend(0.0);
}

pub(super) fn pan_with_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    camera: Single<(&mut Transform, &Projection), With<RtsCamera>>,
) {
    let mut direction = Vec2::ZERO;
    if keys.pressed(KeyCode::ArrowLeft) {
        direction.x -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) {
        direction.x += 1.0;
    }
    if keys.pressed(KeyCode::ArrowDown) {
        direction.y -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowUp) {
        direction.y += 1.0;
    }
    let (mut transform, projection) = camera.into_inner();
    pan(&mut transform, projection, direction, time.delta_secs());
}

pub(super) fn pan_at_screen_edge(
    window: Single<&Window>,
    time: Res<Time>,
    camera: Single<(&mut Transform, &Projection), With<RtsCamera>>,
) {
    // Without focus the player is busy with another program; outside the
    // window the cursor position is `None`.
    if !window.focused {
        return;
    }
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let direction = edge_direction(cursor, window.size(), EDGE_SCROLL_MARGIN);
    let (mut transform, projection) = camera.into_inner();
    pan(&mut transform, projection, direction, time.delta_secs());
}

/// Dragging with the middle button moves the map together with the cursor,
/// like grabbing a sheet of paper.
pub(super) fn pan_with_mouse_drag(
    buttons: Res<ButtonInput<MouseButton>>,
    window: Single<&Window>,
    camera: Single<(&mut Transform, &Projection), With<RtsCamera>>,
    // Where the cursor was on the previous frame of the drag.
    mut last_cursor: Local<Option<Vec2>>,
) {
    let cursor = window.cursor_position();
    if !buttons.pressed(MouseButton::Middle) || cursor.is_none() {
        *last_cursor = None;
        return;
    }

    let (mut transform, projection) = camera.into_inner();
    if let (Some(last), Some(cursor)) = (*last_cursor, cursor) {
        // Window coordinates grow downwards, world coordinates upwards.
        let moved = (cursor - last) * Vec2::new(1.0, -1.0);
        transform.translation -= (moved * scale(projection)).extend(0.0);
    }
    *last_cursor = cursor;
}

/// The wheel zooms towards the cursor, so the point under it stays in
/// place.
pub(super) fn zoom_with_wheel(
    scroll: Res<AccumulatedMouseScroll>,
    window: Single<&Window>,
    camera: Single<(&mut Transform, &mut Projection), With<RtsCamera>>,
) {
    let notches = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / PIXELS_PER_NOTCH,
    };
    if notches == 0.0 {
        return;
    }

    let (mut transform, mut projection) = camera.into_inner();
    let Projection::Orthographic(orthographic) = &mut *projection else {
        return;
    };
    let old_scale = orthographic.scale;
    // Scrolling up (positive notches) zooms in, so the scale shrinks.
    let new_scale =
        (old_scale / ZOOM_STEP.powf(notches)).clamp(MIN_SCALE, MAX_SCALE);
    orthographic.scale = new_scale;

    // Zoom towards the cursor, so the point under it stays in place.
    if let Some(cursor) = window.cursor_position() {
        let center = transform.translation.truncate();
        let target = cursor_to_world(cursor, window.size(), center, old_scale);
        let new_center = zoom_around(center, target, old_scale, new_scale);
        transform.translation = new_center.extend(transform.translation.z);
    }
}

/// Runs after every other camera system and pushes the view back inside the
/// map, whatever moved it: scrolling, zooming or a resized window.
pub(super) fn keep_inside_map(
    grid: Res<Grid>,
    window: Single<&Window>,
    camera: Single<(&mut Transform, &Projection), With<RtsCamera>>,
) {
    let (mut transform, projection) = camera.into_inner();
    let scale = scale(projection);
    // The bars hide the top and the bottom of the window: clamp the part
    // between them. Its center is above the window's when the bottom panel
    // is the taller.
    let bars = (BOTTOM_PANEL_HEIGHT + TOP_BAR_HEIGHT).min(window.height());
    let hidden = Vec2::new(0.0, bars * scale);
    let shift = bars_shift(scale);
    let visible_size = window.size() * scale - hidden;
    let visible_center = transform.translation.truncate() + shift;
    let center =
        clamp_to_map(visible_center, visible_size, grid.world_size()) - shift;
    transform.translation = center.extend(transform.translation.z);
}
