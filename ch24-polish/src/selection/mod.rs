//! Selecting units: click on a unit or drag a box around several, hold Shift
//! to add to the selection, and save selections in control groups with
//! Ctrl + a digit.
//!
//! The selection itself is a marker component, [`Selected`]. Everything that
//! acts on "the selected units" (orders, the command panel) just queries for
//! it.

mod groups;
mod mouse;
mod rings;

use bevy::prelude::*;

use crate::camera::CameraSystems;
use crate::game_state::{GameState, MatchState};
use crate::orders::OrderSystems;

const SELECTION_COLOR: Color = Color::srgb(0.3, 1.0, 0.4);

/// Marks the units the player has selected.
#[derive(Component, Debug)]
pub struct Selected;

/// Selecting units and structures, and control groups.
pub struct SelectionPlugin;

impl Plugin for SelectionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<rings::RingAssets>()
            .init_resource::<mouse::Drag>()
            .init_resource::<groups::ControlGroups>()
            .add_observer(rings::add_selection_ring)
            .add_observer(rings::remove_selection_ring)
            .add_systems(
                Update,
                (
                    mouse::select_with_mouse,
                    groups::use_control_groups,
                    mouse::draw_selection_box,
                )
                    .after(CameraSystems)
                    .after(OrderSystems)
                    .run_if(in_state(MatchState::Running)),
            )
            .add_systems(
                OnExit(GameState::Match),
                |mut groups: ResMut<groups::ControlGroups>,
                 mut drag: ResMut<mouse::Drag>| {
                    *groups = groups::ControlGroups::default();
                    drag.start = None;
                },
            );
    }
}

/// How a new selection combines with the current one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectMode {
    /// The new selection replaces the old one.
    Replace,
    /// The new units are added to the selection (Shift held).
    Add,
}

/// Changes the selection, touching only the units whose state changes.
fn select(
    commands: &mut Commands,
    selected: &Query<Entity, With<Selected>>,
    units: &[Entity],
    mode: SelectMode,
) {
    if mode == SelectMode::Replace {
        for unit in selected {
            if !units.contains(&unit) {
                commands.entity(unit).remove::<Selected>();
            }
        }
    }
    for &unit in units {
        if !selected.contains(unit) {
            commands.entity(unit).insert(Selected);
        }
    }
}

/// The unit whose circle contains `point`; the closest one if several
/// overlap. Units are `(id, position, radius)`.
pub fn unit_at<T>(
    units: impl IntoIterator<Item = (T, Vec2, f32)>,
    point: Vec2,
) -> Option<T> {
    units
        .into_iter()
        .map(|(unit, position, radius)| {
            (unit, position.distance(point), radius)
        })
        .filter(|&(_, distance, radius)| distance <= radius)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(unit, _, _)| unit)
}

/// The units whose center lies inside `area`.
fn units_in_rect<T>(
    units: impl IntoIterator<Item = (T, Vec2, f32)>,
    area: Rect,
) -> Vec<T> {
    units
        .into_iter()
        .filter(|&(_, position, _)| area.contains(position))
        .map(|(unit, _, _)| unit)
        .collect()
}
