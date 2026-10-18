//! The middle of the bottom panel: what is selected.
//!
//! - [`single`]: one unit or structure: its picture, name, health bar and
//!   what it is doing ([`status`]), and, for a structure, its production
//!   [`queue`]. A click on a queued unit cancels it, with a refund.
//! - [`group`]: several, as a grid of small pictures with a health bar each.
//!   A click keeps only that one in the selection; Shift and a click
//!   removes it.

mod group;
mod queue;
mod single;
mod status;

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;

use super::theme::{BUTTON_COLOR, button_color};
use crate::atlas::SpriteAtlas;
use crate::game_state::GameState;
use crate::selection::Selected;
use crate::structures::StructureKind;
use crate::units::{Team, UnitKind};

/// The views of the selection, and the clicks on their pictures.
pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            switch_info_view,
            (
                single::update_identity,
                single::update_health,
                single::update_status,
                queue::update_queue,
                group::update_group_view,
            ),
        )
            .chain()
            .run_if(in_state(GameState::Match)),
    )
    .add_systems(Update, color_info_buttons)
    .add_observer(queue::press_queue_slot)
    .add_observer(group::press_group_slot);
}

/// The contents of the middle box: both views, one shown at a time.
pub fn info_views(atlas: &SpriteAtlas) -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        children![single::single_view(atlas), group::group_view(atlas)],
    )
}

/// A picture from the sprite sheet, `size` pixels wide; the systems set
/// which cell it shows.
fn icon(atlas: &SpriteAtlas, size: f32, marker: impl Component) -> impl Bundle {
    (
        ImageNode::from_atlas_image(
            atlas.image.clone(),
            TextureAtlas {
                layout: atlas.layout.clone(),
                index: 0,
            },
        ),
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            ..default()
        },
        marker,
    )
}

/// A clickable box around a picture, for the queue and the group.
fn picture_button(marker: impl Component) -> impl Bundle {
    (
        bevy::ui_widgets::Button,
        Hovered::default(),
        PictureButton,
        marker,
        Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Px(3.0)),
            ..default()
        },
        BackgroundColor(BUTTON_COLOR),
        Visibility::Hidden,
    )
}

/// Marks the picture buttons of this module, for their hover colors.
#[derive(Component, Default)]
struct PictureButton;

/// The cell of the sprite sheet that pictures an entity.
fn icon_index(
    team: Team,
    unit: Option<&UnitKind>,
    structure: Option<&StructureKind>,
) -> usize {
    match (unit, structure) {
        (Some(unit), _) => unit.sprite().index(team.color()),
        (None, Some(structure)) => structure.sprite().index(),
        (None, None) => 0,
    }
}

/// Points a picture at a cell of the sprite sheet, writing only on a change.
fn set_icon(image: &mut Mut<ImageNode>, index: usize) {
    // Reading first: writing through `image` would mark it as changed.
    if image
        .texture_atlas
        .as_ref()
        .is_some_and(|atlas| atlas.index != index)
        && let Some(atlas) = &mut image.texture_atlas
    {
        atlas.index = index;
    }
}

/// Sets a fill's width as a fraction of its bar, writing only on a change.
fn set_width(node: &mut Mut<Node>, fraction: f32) {
    let width = Val::Percent(fraction.clamp(0.0, 1.0) * 100.0);
    if node.width != width {
        node.width = width;
    }
}

/// Shows or hides a node, writing only on a change.
fn set_shown(visibility: &mut Mut<Visibility>, shown: bool) {
    visibility.set_if_neq(if shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

/// Shows the view that fits the size of the selection.
fn switch_info_view(
    selected: Query<(), With<Selected>>,
    mut single: Single<
        &mut Node,
        (With<single::SingleView>, Without<group::GroupView>),
    >,
    mut group: Single<
        &mut Node,
        (With<group::GroupView>, Without<single::SingleView>),
    >,
) {
    let (single_display, group_display) = match selected.iter().len() {
        0 => (Display::None, Display::None),
        1 => (Display::Flex, Display::None),
        _ => (Display::None, Display::Flex),
    };
    if single.display != single_display {
        single.display = single_display;
    }
    if group.display != group_display {
        group.display = group_display;
    }
}

/// Hover and press colors for the queue and group pictures.
fn color_info_buttons(
    mut buttons: Query<
        (&Hovered, Has<Pressed>, &mut BackgroundColor),
        With<PictureButton>,
    >,
) {
    for (hovered, pressed, mut background) in &mut buttons {
        let color = button_color(pressed, hovered.get(), true);
        background.set_if_neq(BackgroundColor(color));
    }
}
