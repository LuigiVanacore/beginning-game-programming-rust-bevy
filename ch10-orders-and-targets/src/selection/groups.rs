//! Control groups: Ctrl and a digit saves the selection, Shift and a digit
//! adds to the group, the digit alone selects the group again.

use bevy::prelude::*;

use super::{SelectMode, Selected, select};
use crate::units::UnitKind;

/// The saved selections, one per digit key.
#[derive(Resource, Default)]
pub(super) struct ControlGroups([Vec<Entity>; 10]);

/// Ctrl + digit saves the selection as a group, Shift + digit adds the
/// selection to the group, and the digit alone selects the group again.
pub(super) fn use_control_groups(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut groups: ResMut<ControlGroups>,
    selected: Query<Entity, With<Selected>>,
    units: Query<(), With<UnitKind>>,
) {
    let Some(digit) =
        (0..10).find(|&digit| keys.just_pressed(digit_key(digit)))
    else {
        return;
    };
    let group = &mut groups.0[digit];
    // Units that died since the group was saved are gone: forget them.
    group.retain(|&unit| units.contains(unit));

    if keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]) {
        *group = selected.iter().collect();
    } else if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        for unit in &selected {
            if !group.contains(&unit) {
                group.push(unit);
            }
        }
    } else if !group.is_empty() {
        select(&mut commands, &selected, group, SelectMode::Replace);
    }
}

fn digit_key(digit: usize) -> KeyCode {
    const KEYS: [KeyCode; 10] = [
        KeyCode::Digit0,
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    KEYS[digit]
}
