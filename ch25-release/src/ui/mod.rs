//! The interface, built with `bevy_ui`. It is symmetric: a bar across the
//! top, and a panel across the bottom with a square at each end.
//!
//! ```text
//! ┌──────────────────────────────────────────────────────────────────┐
//! │ [Menu] 04:12  │ Crystals 350 +120/min  Supply 18/30  [Workers] │ mode │
//! ├──────────────────────────────────────────────────────────────────┤
//! │                                                                  │
//! │                            the world                             │
//! │                                                                  │
//! │                      « notices »                    [ tooltip ]  │
//! ├────────────┬──────────────────────────────────────┬──────────────┤
//! │            │ [picture] Barracks                   │ [Q] [W] [E]  │
//! │  minimap   │ ███████░░ 900/1000                   │ [A] [S] [D]  │
//! │            │ Training: Trooper 45%  [▣][▣][□]     │ [Z] [X] [C]  │
//! └────────────┴──────────────────────────────────────┴──────────────┘
//! ```
//!
//! - [`hud`]: the top bar.
//! - [`minimap`]: the bottom left square.
//! - [`info`]: the selection, in the middle.
//! - [`card`]: the command card, the bottom right square, and its tooltip.
//! - [`notices`]: short messages above the panel.
//! - [`menu`]: the screens around a match.
//! - [`theme`]: the colors and sizes they share.

mod card;
mod hud;
mod info;
mod menu;
mod minimap;
mod notices;
mod theme;

use bevy::prelude::*;

use crate::atlas::SpriteAtlas;
use crate::camera::{BOTTOM_PANEL_HEIGHT, BlocksWorldInput};
use crate::game_state::GameState;
use theme::{
    BLOCK_HEIGHT, BLOCK_WIDTH, BORDER_COLOR, GAP, PADDING, PANEL_COLOR, inset,
};

/// The interface: top bar, minimap, selection panel and command card.
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        // Each part of the interface registers its own systems.
        app.add_plugins((
            menu::plugin,
            hud::plugin,
            minimap::plugin,
            info::plugin,
            card::plugin,
            notices::plugin,
        ))
        // The in-game interface exists only during a match.
        .add_systems(OnEnter(GameState::Match), spawn_interface);
    }
}

fn spawn_interface(mut commands: Commands, atlas: Res<SpriteAtlas>) {
    commands.spawn((
        // The root covers the window and holds the two bars; it doesn't
        // block the world itself, only the bars do.
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
        DespawnOnExit(GameState::Match),
        children![
            hud::top_bar(),
            notices::notice_line(),
            card::tooltip(),
            bottom_panel(&atlas),
        ],
    ));
}

/// The panel along the bottom of the window: minimap, information about
/// the selection, command card.
fn bottom_panel(atlas: &SpriteAtlas) -> impl Bundle {
    let side_block = Node {
        width: Val::Px(BLOCK_WIDTH),
        height: Val::Px(BLOCK_HEIGHT),
        ..default()
    };
    let minimap_block = Node {
        justify_content: JustifyContent::Center,
        ..side_block.clone()
    };
    let info_block = Node {
        flex_grow: 1.0,
        height: Val::Px(BLOCK_HEIGHT),
        ..default()
    };
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(BOTTOM_PANEL_HEIGHT),
            padding: UiRect::all(Val::Px(PADDING)),
            column_gap: Val::Px(GAP),
            border: UiRect::top(Val::Px(1.0)),
            ..default()
        },
        BackgroundColor(PANEL_COLOR),
        BorderColor::all(BORDER_COLOR),
        BlocksWorldInput,
        children![
            (inset(minimap_block), children![minimap::minimap_node()]),
            (inset(info_block), children![info::info_views(atlas)]),
            (inset(side_block), children![card::card_grid()]),
        ],
    )
}
