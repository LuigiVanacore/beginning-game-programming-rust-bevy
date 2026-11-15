//! The camera's math, in small pure functions apart from the systems that
//! use them.

use bevy::prelude::*;

/// Which way to scroll when the cursor is at `cursor` (window coordinates,
/// `y` pointing down): `-1`, `0` or `1` on each axis, in world directions.
pub(super) fn edge_direction(
    cursor: Vec2,
    window_size: Vec2,
    margin: f32,
) -> Vec2 {
    let mut direction = Vec2::ZERO;
    if cursor.x < margin {
        direction.x = -1.0;
    } else if cursor.x > window_size.x - margin {
        direction.x = 1.0;
    }
    // The top of the window is north.
    if cursor.y < margin {
        direction.y = 1.0;
    } else if cursor.y > window_size.y - margin {
        direction.y = -1.0;
    }
    direction
}

/// The world position under the cursor. The camera looks at `center`, in the
/// middle of the window, and shows `scale` world units per pixel.
pub(super) fn cursor_to_world(
    cursor: Vec2,
    window_size: Vec2,
    center: Vec2,
    scale: f32,
) -> Vec2 {
    let from_middle = (cursor - window_size / 2.0) * Vec2::new(1.0, -1.0);
    center + from_middle * scale
}

/// The new camera center after zooming from `old_scale` to `new_scale` so
/// that `target` stays at the same spot on the screen.
pub(super) fn zoom_around(
    center: Vec2,
    target: Vec2,
    old_scale: f32,
    new_scale: f32,
) -> Vec2 {
    // The target's distance from the center, measured on screen, must not
    // change; measured in the world it shrinks or grows with the scale.
    target - (target - center) * (new_scale / old_scale)
}

/// Moves the center of a view of `view_size` so that the view stays inside a
/// map of `map_size` whose south-west corner is the origin. On an axis where
/// the view is larger than the map, the map is centered instead.
pub(super) fn clamp_to_map(
    center: Vec2,
    view_size: Vec2,
    map_size: Vec2,
) -> Vec2 {
    let half_view = view_size / 2.0;
    let clamp_axis = |center: f32, half_view: f32, map_size: f32| {
        if half_view * 2.0 >= map_size {
            map_size / 2.0
        } else {
            center.clamp(half_view, map_size - half_view)
        }
    };
    Vec2::new(
        clamp_axis(center.x, half_view.x, map_size.x),
        clamp_axis(center.y, half_view.y, map_size.y),
    )
}
