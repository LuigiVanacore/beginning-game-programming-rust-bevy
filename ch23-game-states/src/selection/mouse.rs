//! Selecting with the mouse: a click picks one unit or structure, a drag
//! draws a box around several units. Shift adds to the selection.

use bevy::prelude::*;

use super::{
    SELECTION_COLOR, SelectMode, Selected, select, unit_at, units_in_rect,
};
use crate::camera::WorldCursor;
use crate::units::{Body, Locomotion, PLAYER_TEAM, Team};

/// The cursor must move this many pixels, with the button held, for a click
/// to become a selection box.
const DRAG_THRESHOLD: f32 = 6.0;

/// Where a left-button drag started, while the button is held.
#[derive(Resource, Default)]
pub(super) struct Drag {
    pub start: Option<DragStart>,
}

#[derive(Clone, Copy)]
pub(super) struct DragStart {
    /// In window pixels: decides when a click becomes a drag.
    screen: Vec2,
    /// In world units: the corner of the box stays on the same spot of the
    /// map even if the camera scrolls during the drag.
    world: Vec2,
}

/// The player's selectable entities: id, position, radius, and whether it
/// moves (a unit) or not (a structure).
type Candidate = (Entity, Vec2, f32, bool);

pub(super) fn select_with_mouse(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    window: Single<&Window>,
    world_cursor: Res<WorldCursor>,
    mut drag: ResMut<Drag>,
    selectable: Query<(Entity, &Transform, &Body, &Team, Has<Locomotion>)>,
    selected: Query<Entity, With<Selected>>,
) {
    let (Some(screen), Some(world)) =
        (window.cursor_position(), world_cursor.0)
    else {
        // Released where the world can't be pointed at: the drag is off.
        if buttons.just_released(MouseButton::Left) {
            drag.start = None;
        }
        return;
    };
    if buttons.just_pressed(MouseButton::Left) {
        drag.start = Some(DragStart { screen, world });
    }
    if !buttons.just_released(MouseButton::Left) {
        return;
    }
    let Some(start) = drag.start.take() else {
        return;
    };

    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let own = own_candidates(&selectable);
    if start.screen.distance(screen) < DRAG_THRESHOLD {
        select_clicked(&mut commands, &selected, &own, world, shift);
    } else {
        let area = Rect::from_corners(start.world, world);
        select_boxed(&mut commands, &selected, &own, area, shift);
    }
}

/// What can be selected: only the player's own units and structures.
fn own_candidates(
    selectable: &Query<(Entity, &Transform, &Body, &Team, Has<Locomotion>)>,
) -> Vec<Candidate> {
    selectable
        .iter()
        .filter(|(.., team, _)| **team == PLAYER_TEAM)
        .map(|(entity, transform, body, _, mobile)| {
            (
                entity,
                transform.translation.truncate(),
                body.radius,
                mobile,
            )
        })
        .collect()
}

/// A click: the unit under the cursor becomes the selection. With Shift it
/// is added, or taken out if it was already selected.
fn select_clicked(
    commands: &mut Commands,
    selected: &Query<Entity, With<Selected>>,
    own: &[Candidate],
    world: Vec2,
    shift: bool,
) {
    let circles = own
        .iter()
        .map(|&(entity, position, radius, _)| (entity, position, radius));
    match (unit_at(circles, world), shift) {
        (Some(unit), true) if selected.contains(unit) => {
            commands.entity(unit).remove::<Selected>();
        }
        (Some(unit), true) => {
            commands.entity(unit).insert(Selected);
        }
        (clicked, false) => {
            let units: Vec<Entity> = clicked.into_iter().collect();
            select(commands, selected, &units, SelectMode::Replace);
        }
        // Shift + click on empty ground changes nothing.
        (None, true) => {}
    }
}

/// A box picks units only: structures are selected with a click.
fn select_boxed(
    commands: &mut Commands,
    selected: &Query<Entity, With<Selected>>,
    own: &[Candidate],
    area: Rect,
    shift: bool,
) {
    let mobile = own
        .iter()
        .filter(|(.., mobile)| *mobile)
        .map(|&(entity, position, radius, _)| (entity, position, radius));
    let units = units_in_rect(mobile, area);
    let mode = if shift {
        SelectMode::Add
    } else {
        SelectMode::Replace
    };
    select(commands, selected, &units, mode);
}

pub(super) fn draw_selection_box(
    drag: Res<Drag>,
    window: Single<&Window>,
    world_cursor: Res<WorldCursor>,
    mut gizmos: Gizmos,
) {
    let (Some(start), Some(screen), Some(world)) =
        (drag.start, window.cursor_position(), world_cursor.0)
    else {
        return;
    };
    if start.screen.distance(screen) >= DRAG_THRESHOLD {
        let area = Rect::from_corners(start.world, world);
        gizmos.rect_2d(area.center(), area.size(), SELECTION_COLOR);
    }
}
