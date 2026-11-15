//! The look of the interface in one place: colors, sizes, and the small
//! building blocks that every part of it uses. Changing the style of the game
//! means changing this file, not hunting for colors in every panel.

use bevy::prelude::*;

use crate::camera::BOTTOM_PANEL_HEIGHT;

/// The bars and the bottom panel.
pub const PANEL_COLOR: Color = Color::srgba(0.06, 0.07, 0.1, 0.95);
/// The thin line between the panels and the world.
pub const BORDER_COLOR: Color = Color::srgb(0.24, 0.27, 0.34);
/// The darker boxes inside the bottom panel: minimap, selection, card.
pub const INSET_COLOR: Color = Color::srgb(0.025, 0.03, 0.045);

pub const TEXT_COLOR: Color = Color::srgb(0.9, 0.9, 0.85);
/// Secondary text: labels, hints, disabled buttons.
pub const DIM_TEXT_COLOR: Color = Color::srgb(0.55, 0.57, 0.62);
pub const ACCENT_COLOR: Color = Color::srgb(1.0, 0.6, 0.35);
pub const CRYSTAL_COLOR: Color = Color::srgb(0.5, 0.9, 1.0);
pub const WARNING_COLOR: Color = Color::srgb(1.0, 0.35, 0.3);

pub const BUTTON_COLOR: Color = Color::srgb(0.16, 0.18, 0.24);
pub const BUTTON_HOVER_COLOR: Color = Color::srgb(0.25, 0.28, 0.36);
pub const BUTTON_PRESSED_COLOR: Color = Color::srgb(0.38, 0.41, 0.5);
pub const BUTTON_DISABLED_COLOR: Color = Color::srgb(0.1, 0.11, 0.14);
/// A button that is on: the chosen difficulty, the open page.
pub const BUTTON_CHOSEN_COLOR: Color = Color::srgb(0.2, 0.45, 0.75);

/// The empty part of a health or progress bar.
pub const BAR_BACK_COLOR: Color = Color::srgb(0.12, 0.13, 0.16);
pub const PROGRESS_COLOR: Color = Color::srgb(0.4, 0.8, 1.0);

pub const FONT_SIZE: f32 = 15.0;
pub const SMALL_FONT_SIZE: f32 = 12.0;
pub const TITLE_FONT_SIZE: f32 = 18.0;

/// The space between the parts of a panel, and around them.
pub const GAP: f32 = 6.0;
pub const PADDING: f32 = 8.0;
/// The minimap and the command card sit in two blocks of the same size, one
/// in each bottom corner: the panel is symmetric. The height leaves out the
/// padding and the panel's 1-pixel top border.
pub const BLOCK_HEIGHT: f32 = BOTTOM_PANEL_HEIGHT - 2.0 * PADDING - 1.0;
pub const BLOCK_WIDTH: f32 = 240.0;
/// The border inside a block, around the minimap or the buttons.
pub const BLOCK_PADDING: f32 = 4.0;

/// A text with the interface's font, in the given size and color.
pub fn label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

/// The dark box of one of the three parts of the bottom panel.
pub fn inset(node: Node) -> impl Bundle {
    (
        Node {
            padding: UiRect::all(Val::Px(BLOCK_PADDING)),
            border: UiRect::all(Val::Px(1.0)),
            ..node
        },
        BackgroundColor(INSET_COLOR),
        BorderColor::all(BORDER_COLOR),
    )
}

/// The color of a button: pressed, under the cursor, or at rest. A disabled
/// button only lights up a little under the cursor, so the player still sees
/// which one they point at.
pub fn button_color(pressed: bool, hovered: bool, enabled: bool) -> Color {
    match (enabled, pressed, hovered) {
        (false, _, true) => BUTTON_COLOR,
        (false, _, false) => BUTTON_DISABLED_COLOR,
        (true, true, _) => BUTTON_PRESSED_COLOR,
        (true, false, true) => BUTTON_HOVER_COLOR,
        (true, false, false) => BUTTON_COLOR,
    }
}

/// Green when healthy, yellow when hurt, red when nearly dead.
pub fn health_color(fraction: f32) -> Color {
    if fraction > 0.6 {
        Color::srgb(0.3, 0.85, 0.35)
    } else if fraction > 0.3 {
        Color::srgb(0.95, 0.8, 0.25)
    } else {
        Color::srgb(0.95, 0.3, 0.25)
    }
}

/// A bar: a dark track with a colored fill, whose width the caller updates
/// through the `Fill` marker it chooses.
pub fn bar(height: f32, fill: impl Bundle, color: Color) -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(height),
            ..default()
        },
        BackgroundColor(BAR_BACK_COLOR),
        children![(
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(color),
            fill,
        )],
    )
}
