//! The screens around a match: the main menu, the pause screen and the
//! victory or defeat screen. Each one lives as long as its state, thanks to
//! `DespawnOnExit`.

use bevy::app::AppExit;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, Button};

use super::theme::{
    ACCENT_COLOR as TITLE_COLOR, BUTTON_CHOSEN_COLOR, BUTTON_COLOR, FONT_SIZE,
    TEXT_COLOR, button_color, label,
};
use crate::ai::Difficulty;
use crate::game_state::{GameState, MatchResult, MatchState};

const BACKDROP_COLOR: Color = Color::srgba(0.03, 0.03, 0.05, 0.75);

/// What a menu button does.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum MenuButton {
    Difficulty(Difficulty),
    Play,
    Quit,
    Resume,
    PlayAgain,
    MainMenu,
}

/// The menu screens and their buttons.
pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Menu), spawn_main_menu)
        .add_systems(OnEnter(MatchState::Paused), spawn_pause_screen)
        .add_systems(OnEnter(MatchState::Over), spawn_result_screen)
        .add_systems(Update, color_menu_buttons)
        .add_observer(press_menu_button);
}

/// A full-screen, darkened layer with a centered column of content.
fn screen(state_scope: impl Bundle) -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(14.0),
            ..default()
        },
        BackgroundColor(BACKDROP_COLOR),
        // Above the in-game interface.
        GlobalZIndex(10),
        state_scope,
    )
}

fn menu_button(caption: &str, action: MenuButton) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        action,
        Node {
            width: Val::Px(220.0),
            padding: UiRect::all(Val::Px(10.0)),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(BUTTON_COLOR),
        children![label(caption, FONT_SIZE + 3.0, TEXT_COLOR)],
    )
}

fn spawn_main_menu(mut commands: Commands) {
    commands.spawn((
        screen(DespawnOnExit(GameState::Menu)),
        children![
            label("DUSTFALL", 64.0, TITLE_COLOR),
            label(
                "Two colonies, one dusty planet, not enough crystals.",
                FONT_SIZE + 2.0,
                TEXT_COLOR
            ),
            label("Difficulty", FONT_SIZE, TEXT_COLOR),
            (
                Node {
                    column_gap: Val::Px(10.0),
                    ..default()
                },
                children![
                    menu_button(
                        "Easy",
                        MenuButton::Difficulty(Difficulty::Easy)
                    ),
                    menu_button(
                        "Normal",
                        MenuButton::Difficulty(Difficulty::Normal)
                    ),
                    menu_button(
                        "Hard",
                        MenuButton::Difficulty(Difficulty::Hard)
                    ),
                ],
            ),
            menu_button("Play", MenuButton::Play),
            menu_button("Quit", MenuButton::Quit),
        ],
    ));
}

fn spawn_pause_screen(mut commands: Commands) {
    commands.spawn((
        screen(DespawnOnExit(MatchState::Paused)),
        children![
            label("Paused", 48.0, TITLE_COLOR),
            label("Press P to resume", FONT_SIZE, TEXT_COLOR),
            menu_button("Resume", MenuButton::Resume),
            menu_button("Main menu", MenuButton::MainMenu),
        ],
    ));
}

fn spawn_result_screen(
    mut commands: Commands,
    result: Option<Res<MatchResult>>,
) {
    let (title, subtitle) = match result.as_deref() {
        Some(MatchResult::Victory) => {
            ("Victory", "The enemy colony has fallen.")
        }
        _ => ("Defeat", "Your colony has fallen."),
    };
    commands.spawn((
        screen(DespawnOnExit(MatchState::Over)),
        children![
            label(title, 56.0, TITLE_COLOR),
            label(subtitle, FONT_SIZE + 2.0, TEXT_COLOR),
            menu_button("Play again", MenuButton::PlayAgain),
            menu_button("Main menu", MenuButton::MainMenu),
        ],
    ));
}

/// Hover and press colors; the chosen difficulty stays highlighted.
fn color_menu_buttons(
    difficulty: Res<Difficulty>,
    mut buttons: Query<(
        &MenuButton,
        &Hovered,
        Has<Pressed>,
        &mut BackgroundColor,
    )>,
) {
    for (action, hovered, pressed, mut background) in &mut buttons {
        let chosen = *action == MenuButton::Difficulty(*difficulty);
        let color = if chosen && !pressed {
            BUTTON_CHOSEN_COLOR
        } else {
            button_color(pressed, hovered.get(), true)
        };
        background.set_if_neq(BackgroundColor(color));
    }
}

/// Observer: a menu button was clicked.
fn press_menu_button(
    activate: On<Activate>,
    buttons: Query<&MenuButton>,
    mut difficulty: ResMut<Difficulty>,
    mut game: ResMut<NextState<GameState>>,
    mut match_state: ResMut<NextState<MatchState>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(action) = buttons.get(activate.entity) else {
        return;
    };
    match *action {
        MenuButton::Difficulty(chosen) => *difficulty = chosen,
        MenuButton::Play => game.set(GameState::Match),
        MenuButton::Quit => {
            exit.write(AppExit::Success);
        }
        MenuButton::Resume => match_state.set(MatchState::Running),
        // Entering the same state again runs OnExit and OnEnter: the old
        // match is cleaned up and a new one starts. The sub-state keeps its
        // value when its parent is entered again, so it is set explicitly.
        MenuButton::PlayAgain => {
            game.set(GameState::Match);
            match_state.set(MatchState::Running);
        }
        MenuButton::MainMenu => game.set(GameState::Menu),
    }
}
