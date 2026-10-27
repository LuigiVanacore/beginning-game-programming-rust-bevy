//! The buttons of the top bar: Menu pauses the match, Workers jumps to the
//! idle workers.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::{PauseButton, WorkersButton};
use crate::camera::{RtsCamera, center_view_on};
use crate::game_state::MatchState;
use crate::orders::Order;
use crate::selection::Selected;
use crate::units::{PLAYER_TEAM, Team, UnitKind};

/// Observer: the pause button pauses the match, which opens the pause screen.
///
/// It sees every button press, including those of the main menu, where
/// `State<MatchState>` does not exist: hence the `Option`.
pub fn press_pause_button(
    activate: On<Activate>,
    buttons: Query<(), With<PauseButton>>,
    state: Option<Res<State<MatchState>>>,
    mut next: ResMut<NextState<MatchState>>,
) {
    let Some(state) = state else {
        return;
    };
    if buttons.contains(activate.entity) && *state.get() == MatchState::Running
    {
        next.set(MatchState::Paused);
    }
}

/// The units the workers button looks at.
type Workers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Team,
        &'static UnitKind,
        &'static Order,
        &'static Transform,
    ),
    Without<RtsCamera>,
>;

/// Observer: the workers button selects the next idle worker and centers the
/// view on it. Pressing it again goes through the idle workers in turn.
pub fn press_workers_button(
    activate: On<Activate>,
    mut commands: Commands,
    buttons: Query<(), With<WorkersButton>>,
    workers: Workers,
    selected: Query<Entity, With<Selected>>,
    camera: Single<(&mut Transform, &Projection), With<RtsCamera>>,
    mut next: Local<usize>,
) {
    if !buttons.contains(activate.entity) {
        return;
    }
    let idle = idle_workers(&workers);
    if idle.is_empty() {
        return;
    }
    let (worker, position) = idle[*next % idle.len()];
    *next = next.wrapping_add(1);

    for entity in &selected {
        commands.entity(entity).remove::<Selected>();
    }
    commands.entity(worker).insert(Selected);
    let (mut transform, projection) = camera.into_inner();
    center_view_on(&mut transform, projection, position);
}

/// The player's idle workers and where they are, in a stable order so that
/// "the next one" means something.
fn idle_workers(workers: &Workers) -> Vec<(Entity, Vec2)> {
    let mut idle: Vec<(Entity, Vec2)> = workers
        .iter()
        .filter(|(_, team, kind, order, _)| {
            **team == PLAYER_TEAM
                && **kind == UnitKind::Worker
                && **order == Order::Idle
        })
        .map(|(entity, .., transform)| {
            (entity, transform.translation.truncate())
        })
        .collect();
    idle.sort_by_key(|(entity, _)| *entity);
    idle
}
