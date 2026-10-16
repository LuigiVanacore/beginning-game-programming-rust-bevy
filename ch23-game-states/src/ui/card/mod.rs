//! The command card, in the bottom right corner: a 3×3 grid of buttons, one
//! per slot of the [`CommandCard`] resource, with the key of each slot in its
//! corner. What the slots hold depends on the selection ([`actions`]):
//!
//! | Selection  | Main page                          | Build page            |
//! |------------|------------------------------------|-----------------------|
//! | Structures | units to train; Cancel (C)         |                       |
//! | Workers    | Build (Q), Stop (S)                | structures; Back (C)  |
//! | Army       | Attack-move (A), Stop (S)          |                       |
//!
//! A command that would be refused now (too few crystals, a missing
//! structure) is greyed out; a [`tooltip`] above the card gives the details.
//! The buttons don't run any game logic: a click sends the same
//! [`PlayerCommand`] message as the slot's key.

mod actions;
mod tooltip;

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, Button};

use super::theme::{
    BUTTON_COLOR, CRYSTAL_COLOR, DIM_TEXT_COLOR, GAP, SMALL_FONT_SIZE,
    TEXT_COLOR, button_color, label,
};
use crate::game_state::GameState;
use crate::orders::{CARD_SLOTS, CardAction, CommandCard, PlayerCommand};

pub use tooltip::{tooltip, weapon_line};

/// The card: filled from the selection, drawn, and clicked.
pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            (actions::fill_command_card, update_card_buttons).chain(),
            tooltip::update_tooltip,
        )
            .run_if(in_state(GameState::Match)),
    )
    .add_systems(Update, color_card_buttons)
    .add_observer(activate_card_button);
}

/// A button of the card, with the number of its slot.
#[derive(Component)]
pub struct CardButton(usize);

/// The name of the command on a card button.
#[derive(Component)]
pub struct CardLabel;

/// The cost on a card button, empty for free commands.
#[derive(Component)]
pub struct CardCost;

/// The grid of card buttons, all hidden until something is selected.
pub fn card_grid() -> impl Bundle {
    (
        Node {
            display: Display::Grid,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            grid_template_columns: RepeatedGridTrack::flex(3, 1.0),
            grid_template_rows: RepeatedGridTrack::flex(3, 1.0),
            row_gap: Val::Px(GAP),
            column_gap: Val::Px(GAP),
            ..default()
        },
        Children::spawn(SpawnIter((0..CARD_SLOTS).map(card_button))),
    )
}

fn card_button(slot: usize) -> impl Bundle {
    (
        // Bevy's headless button: it tracks presses and sends Activate.
        Button,
        Hovered::default(),
        CardButton(slot),
        Node {
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::all(Val::Px(3.0)),
            border_radius: BorderRadius::all(Val::Px(3.0)),
            ..default()
        },
        BackgroundColor(BUTTON_COLOR),
        Visibility::Hidden,
        children![
            // The key, in the top left corner.
            label(CommandCard::key_name(slot), SMALL_FONT_SIZE, DIM_TEXT_COLOR),
            (
                label("", SMALL_FONT_SIZE, TEXT_COLOR),
                TextLayout::justify(Justify::Center),
                Node {
                    align_self: AlignSelf::Center,
                    ..default()
                },
                CardLabel,
            ),
            (
                label("", SMALL_FONT_SIZE, CRYSTAL_COLOR),
                Node {
                    align_self: AlignSelf::FlexEnd,
                    ..default()
                },
                CardCost,
            ),
        ],
    )
}

/// Shows, hides and labels the buttons when the card changes.
fn update_card_buttons(
    card: Res<CommandCard>,
    mut buttons: Query<(&CardButton, &mut Visibility, &Children)>,
    mut labels: Query<
        (&mut Text, &mut TextColor),
        (With<CardLabel>, Without<CardCost>),
    >,
    mut costs: Query<&mut Text, (With<CardCost>, Without<CardLabel>)>,
) {
    if !card.is_changed() {
        return;
    }
    for (button, mut visibility, children) in &mut buttons {
        let action = card.slots[button.0].as_ref();
        visibility.set_if_neq(if action.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        for &child in children {
            if let Ok((mut text, mut color)) = labels.get_mut(child) {
                write_label(action, &mut text, &mut color);
            }
            if let Ok(mut text) = costs.get_mut(child) {
                text.0 = action
                    .and_then(|action| action.cost)
                    .map(|cost| cost.to_string())
                    .unwrap_or_default();
            }
        }
    }
}

/// The name of the command, dim when it can't be used now.
fn write_label(
    action: Option<&CardAction>,
    text: &mut Text,
    color: &mut Mut<TextColor>,
) {
    text.0 = action
        .map(|action| action.label.clone())
        .unwrap_or_default();
    let enabled = action.is_some_and(|action| action.enabled);
    color.set_if_neq(TextColor(if enabled {
        TEXT_COLOR
    } else {
        DIM_TEXT_COLOR
    }));
}

/// Colors the buttons: under the cursor, pressed, or greyed out.
fn color_card_buttons(
    card: Res<CommandCard>,
    mut buttons: Query<(
        &CardButton,
        &Hovered,
        Has<Pressed>,
        &mut BackgroundColor,
    )>,
) {
    for (button, hovered, pressed, mut background) in &mut buttons {
        let enabled = card.slots[button.0]
            .as_ref()
            .is_some_and(|action| action.enabled);
        let color = button_color(pressed, hovered.get(), enabled);
        background.set_if_neq(BackgroundColor(color));
    }
}

/// Observer: a card button was clicked. It sends the command of its slot,
/// exactly as if the player had pressed the key.
fn activate_card_button(
    activate: On<Activate>,
    buttons: Query<&CardButton>,
    card: Res<CommandCard>,
    mut player_commands: MessageWriter<PlayerCommand>,
) {
    if let Ok(button) = buttons.get(activate.entity)
        && let Some(action) = &card.slots[button.0]
    {
        player_commands.write(action.command);
    }
}
