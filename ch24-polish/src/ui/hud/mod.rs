//! The top bar, in three zones of which the two at the sides have the same
//! width, so the middle one is centered on the window:
//!
//! - left: the menu button and the match clock;
//! - middle: crystals and their income, supply, workers;
//! - right: what the next click does, when it is not a plain selection.
//!
//! [`readouts`] keeps the numbers up to date; [`buttons`] handles the
//! clicks.

mod buttons;
mod readouts;

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

use super::theme::{
    ACCENT_COLOR, BORDER_COLOR, BUTTON_COLOR, CRYSTAL_COLOR, DIM_TEXT_COLOR,
    FONT_SIZE, PADDING, PANEL_COLOR, SMALL_FONT_SIZE, TEXT_COLOR, button_color,
    label,
};
use crate::camera::{BlocksWorldInput, TOP_BAR_HEIGHT};
use crate::game_state::{GameState, MatchState};
use crate::orders::CommandMode;

/// The top bar's systems and button observers.
pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Match), readouts::reset_top_bar)
        .add_systems(
            Update,
            readouts::tick_clock.run_if(in_state(MatchState::Running)),
        )
        .add_systems(
            Update,
            (
                readouts::update_clock,
                readouts::update_crystals,
                readouts::update_supply,
                readouts::update_workers,
                update_mode_text,
            )
                .run_if(in_state(GameState::Match)),
        )
        .add_systems(Update, color_top_bar_buttons)
        .add_observer(buttons::press_pause_button)
        .add_observer(buttons::press_workers_button);
}

/// The text with the time since the match started.
#[derive(Component)]
pub struct ClockText;

/// The top bar's text showing the player's crystals.
#[derive(Component)]
pub struct CrystalsText;

/// The crystals gained over the last minute.
#[derive(Component)]
pub struct IncomeText;

/// The top bar's text showing the player's supply.
#[derive(Component)]
pub struct SupplyText;

/// The button that counts the workers and selects an idle one.
#[derive(Component)]
pub struct WorkersButton;

/// The text inside [`WorkersButton`].
#[derive(Component)]
pub struct WorkersText;

/// The text that explains the current command mode.
#[derive(Component)]
pub struct ModeText;

/// The button that pauses the match and opens the pause screen.
#[derive(Component)]
pub struct PauseButton;

/// A button of the top bar, for the hover colors.
#[derive(Component)]
pub struct TopBarButton;

/// The top bar, for the interface's root.
pub fn top_bar() -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(TOP_BAR_HEIGHT),
            padding: UiRect::horizontal(Val::Px(PADDING)),
            align_items: AlignItems::Center,
            border: UiRect::bottom(Val::Px(1.0)),
            ..default()
        },
        BackgroundColor(PANEL_COLOR),
        BorderColor::all(BORDER_COLOR),
        BlocksWorldInput,
        children![left_zone(), middle_zone(), right_zone()],
    )
}

fn left_zone() -> impl Bundle {
    (
        zone(JustifyContent::FlexStart, 1.0),
        children![
            bar_button(PauseButton, label("Menu (P)", FONT_SIZE, TEXT_COLOR)),
            (label("00:00", FONT_SIZE, TEXT_COLOR), ClockText),
        ],
    )
}

fn middle_zone() -> impl Bundle {
    (
        zone(JustifyContent::Center, 2.0),
        children![
            (label("Crystals 0", FONT_SIZE, CRYSTAL_COLOR), CrystalsText),
            (label("+0/min", SMALL_FONT_SIZE, DIM_TEXT_COLOR), IncomeText),
            (label("Supply 0/0", FONT_SIZE, TEXT_COLOR), SupplyText),
            bar_button(
                WorkersButton,
                (label("", FONT_SIZE, TEXT_COLOR), WorkersText)
            ),
        ],
    )
}

fn right_zone() -> impl Bundle {
    (
        zone(JustifyContent::FlexEnd, 1.0),
        children![(label("", FONT_SIZE, ACCENT_COLOR), ModeText)],
    )
}

/// One of the three zones. The two at the sides grow by the same amount from
/// a zero base, so they are always equally wide.
fn zone(justify: JustifyContent, grow: f32) -> Node {
    Node {
        flex_grow: grow,
        flex_basis: Val::Px(0.0),
        justify_content: justify,
        align_items: AlignItems::Center,
        column_gap: Val::Px(14.0),
        ..default()
    }
}

/// A small flat button of the top bar.
fn bar_button(marker: impl Component, text: impl Bundle) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        TopBarButton,
        marker,
        Node {
            padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
            border_radius: BorderRadius::all(Val::Px(3.0)),
            ..default()
        },
        BackgroundColor(BUTTON_COLOR),
        children![text],
    )
}

/// Explains what the next click does in attack-move and placement modes.
fn update_mode_text(
    mode: Res<CommandMode>,
    mut text: Single<&mut Text, With<ModeText>>,
) {
    let wanted = match *mode {
        CommandMode::Normal => String::new(),
        CommandMode::AttackMove => {
            "Attack-move: left click a destination, right click cancels"
                .to_string()
        }
        CommandMode::Place(kind) => format!(
            "Placing {}: left click to build, right click cancels",
            kind.name()
        ),
    };
    text.set_if_neq(Text::new(wanted));
}

/// Hover and press colors for the buttons of the top bar.
fn color_top_bar_buttons(
    mut buttons: Query<
        (&Hovered, Has<Pressed>, &mut BackgroundColor),
        With<TopBarButton>,
    >,
) {
    for (hovered, pressed, mut background) in &mut buttons {
        let color = button_color(pressed, hovered.get(), true);
        background.set_if_neq(BackgroundColor(color));
    }
}
