//! What the player sees of their orders: a circle where units were sent,
//! and a cross under the cursor while choosing an attack-move destination.

use bevy::prelude::*;

use super::CommandMode;
use crate::camera::WorldCursor;
use crate::game_state::{GameState, InMatch};

/// How long the marker of an order stays on screen, in seconds.
const MARKER_SECONDS: f32 = 0.4;
const MARKER_RADIUS: f32 = 18.0;
pub(super) const MOVE_COLOR: Color = Color::srgb(0.3, 1.0, 0.4);
pub(super) const ATTACK_COLOR: Color = Color::srgb(1.0, 0.3, 0.2);

/// A small circle showing where the player sent their units.
#[derive(Component)]
#[require(InMatch = DespawnOnExit(GameState::Match))]
pub(super) struct OrderMarker {
    timer: Timer,
    color: Color,
}

/// A marker of an order at `position`.
pub(super) fn spawn_marker(
    commands: &mut Commands,
    position: Vec2,
    color: Color,
) {
    commands.spawn((
        OrderMarker {
            timer: Timer::from_seconds(MARKER_SECONDS, TimerMode::Once),
            color,
        },
        Transform::from_translation(position.extend(0.0)),
    ));
}

/// Shrinks and fades the markers, and removes them when their time is up.
pub(super) fn draw_order_markers(
    mut commands: Commands,
    time: Res<Time>,
    mut markers: Query<(Entity, &Transform, &mut OrderMarker)>,
    mut gizmos: Gizmos,
) {
    for (entity, transform, mut marker) in &mut markers {
        marker.timer.tick(time.delta());
        if marker.timer.is_finished() {
            commands.entity(entity).despawn();
            continue;
        }
        // The circle shrinks and fades as the timer runs out.
        let left = 1.0 - marker.timer.fraction();
        gizmos.circle_2d(
            transform.translation.truncate(),
            MARKER_RADIUS * left,
            marker.color.with_alpha(left),
        );
    }
}

/// While choosing an attack-move destination, a red cross follows the
/// cursor.
pub(super) fn draw_attack_move_cursor(
    mode: Res<CommandMode>,
    world_cursor: Res<WorldCursor>,
    mut gizmos: Gizmos,
) {
    if *mode != CommandMode::AttackMove {
        return;
    }
    if let Some(cursor) = world_cursor.0 {
        let arm = Vec2::splat(10.0);
        gizmos.line_2d(cursor - arm, cursor + arm, ATTACK_COLOR);
        gizmos.line_2d(
            cursor + Vec2::new(-arm.x, arm.y),
            cursor + Vec2::new(arm.x, -arm.y),
            ATTACK_COLOR,
        );
        gizmos.circle_2d(cursor, 14.0, ATTACK_COLOR);
    }
}
