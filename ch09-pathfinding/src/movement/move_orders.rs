//! Right-click orders: the selected units walk to the cursor, and a small
//! circle shows where they were sent.

use bevy::prelude::*;

use super::groups::group_destinations;
use super::{Path, plan_route};
use crate::camera::WorldCursor;
use crate::map::Grid;
use crate::selection::Selected;
use crate::units::UnitKind;

/// How long the marker of a move order stays on screen, in seconds.
const MARKER_SECONDS: f32 = 0.4;
const MARKER_COLOR: Color = Color::srgb(0.3, 1.0, 0.4);
const MARKER_RADIUS: f32 = 18.0;

/// A small circle showing where the player sent their units.
#[derive(Component)]
pub(super) struct MoveMarker {
    timer: Timer,
}

/// Right click sends the selected units to the cursor, each to its own cell
/// around it.
pub(super) fn issue_move_orders(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    world_cursor: Res<WorldCursor>,
    grid: Res<Grid>,
    selected: Query<(Entity, &Transform, &UnitKind), With<Selected>>,
) {
    if !buttons.just_pressed(MouseButton::Right) || selected.is_empty() {
        return;
    }
    let Some(target) = world_cursor.0 else {
        return;
    };
    let units: Vec<_> = selected
        .iter()
        .map(|(entity, transform, kind)| {
            let position = transform.translation.truncate();
            (entity, position, kind.movement_layer())
        })
        .collect();
    for (unit, destination) in group_destinations(&grid, &units, target) {
        let (_, position, layer) = units
            .iter()
            .find(|(entity, ..)| *entity == unit)
            .expect("group_destinations only returns the units it was given");
        match plan_route(&grid, *position, destination, *layer) {
            Some(path) => commands.entity(unit).insert(path),
            None => commands.entity(unit).remove::<Path>(),
        };
    }
    commands.spawn((
        MoveMarker {
            timer: Timer::from_seconds(MARKER_SECONDS, TimerMode::Once),
        },
        Transform::from_translation(target.extend(0.0)),
    ));
}

/// Shrinks and fades the markers, and removes them when their time is up.
pub(super) fn draw_move_markers(
    mut commands: Commands,
    time: Res<Time>,
    mut markers: Query<(Entity, &Transform, &mut MoveMarker)>,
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
            MARKER_COLOR.with_alpha(left),
        );
    }
}
