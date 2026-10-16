//! The view of a group: a grid of small pictures with a health bar each.
//! A click keeps only that entity in the selection; Shift and a click
//! removes it.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::{icon, icon_index, picture_button, set_icon, set_shown, set_width};
use crate::atlas::SpriteAtlas;
use crate::selection::Selected;
use crate::structures::StructureKind;
use crate::ui::theme::{FONT_SIZE, GAP, TEXT_COLOR, bar, health_color, label};
use crate::units::{Health, Team, UnitKind};

/// The pictures of a group: two rows of twelve.
const GROUP_SLOTS: usize = 24;
const GROUP_COLUMNS: u16 = 12;
const GROUP_ICON_SIZE: f32 = 34.0;

/// The view of a group.
#[derive(Component)]
pub struct GroupView;

/// A picture of the group view, with the entity it shows.
#[derive(Component)]
pub struct GroupSlot {
    index: usize,
    entity: Option<Entity>,
}

/// The picture inside a [`GroupSlot`].
#[derive(Component)]
pub struct GroupIcon;

/// The health bar under a group picture, with the slot's index.
#[derive(Component)]
pub struct GroupHealth(usize);

/// "18 selected", above the group pictures.
#[derive(Component)]
pub struct GroupCountText;

/// What a group picture shows of an entity.
type Member<'a> = (
    Entity,
    &'a Team,
    &'a Health,
    Option<&'a UnitKind>,
    Option<&'a StructureKind>,
);

pub fn group_view(atlas: &SpriteAtlas) -> impl Bundle {
    let slots: Vec<_> = (0..GROUP_SLOTS)
        .map(|index| group_slot(atlas, index))
        .collect();
    (
        GroupView,
        Node {
            display: Display::None,
            flex_direction: FlexDirection::Column,
            width: Val::Percent(100.0),
            row_gap: Val::Px(GAP),
            padding: UiRect::all(Val::Px(GAP)),
            ..default()
        },
        children![
            (label("", FONT_SIZE, TEXT_COLOR), GroupCountText),
            (
                Node {
                    display: Display::Grid,
                    grid_template_columns: RepeatedGridTrack::px(
                        GROUP_COLUMNS,
                        GROUP_ICON_SIZE + 4.0
                    ),
                    row_gap: Val::Px(4.0),
                    column_gap: Val::Px(4.0),
                    ..default()
                },
                Children::spawn(SpawnIter(slots.into_iter())),
            ),
        ],
    )
}

fn group_slot(atlas: &SpriteAtlas, index: usize) -> impl Bundle {
    (
        picture_button(GroupSlot {
            index,
            entity: None,
        }),
        children![
            icon(atlas, GROUP_ICON_SIZE, GroupIcon),
            bar(3.0, GroupHealth(index), health_color(1.0)),
        ],
    )
}

/// Fills the pictures of the group view.
pub fn update_group_view(
    selected: Query<Member, With<Selected>>,
    mut count_text: Single<&mut Text, With<GroupCountText>>,
    mut slots: Query<(&mut GroupSlot, &mut Visibility, &Children)>,
    mut icons: Query<&mut ImageNode, With<GroupIcon>>,
    mut healths: Query<(&GroupHealth, &mut Node, &mut BackgroundColor)>,
) {
    let count = selected.iter().len();
    if count < 2 {
        return;
    }
    count_text.set_if_neq(Text::new(count_title(count)));
    let members = sorted_members(&selected);
    let mut fractions = [0.0; GROUP_SLOTS];
    for (mut slot, mut visibility, children) in &mut slots {
        let member = members.get(slot.index);
        let entity = member.map(|member| member.0);
        if slot.entity != entity {
            slot.entity = entity;
        }
        set_shown(&mut visibility, member.is_some());
        let Some((_, team, health, unit, structure)) = member else {
            continue;
        };
        fractions[slot.index] = health.fraction();
        let index = icon_index(**team, *unit, *structure);
        for &child in children {
            if let Ok(mut image) = icons.get_mut(child) {
                set_icon(&mut image, index);
            }
        }
    }
    for (health, mut node, mut color) in &mut healths {
        let fraction = fractions[health.0];
        set_width(&mut node, fraction);
        color.set_if_neq(BackgroundColor(health_color(fraction)));
    }
}

/// "18 selected", and how many don't fit.
fn count_title(count: usize) -> String {
    let mut title = format!("{count} selected");
    if count > GROUP_SLOTS {
        title += &format!(" ({} not shown)", count - GROUP_SLOTS);
    }
    title
}

/// Structures first, then by kind, so that a group looks the same from one
/// frame to the next.
fn sorted_members<'a>(
    selected: &'a Query<Member, With<Selected>>,
) -> Vec<Member<'a>> {
    let mut members: Vec<_> = selected.iter().collect();
    members.sort_by_key(|(entity, _, _, unit, structure)| {
        let unit = unit.map(|unit| *unit as u8);
        (structure.is_none(), structure.copied(), unit, *entity)
    });
    members
}

/// Observer: a click on a group picture keeps only that entity selected;
/// with Shift, it removes the entity from the selection.
pub fn press_group_slot(
    activate: On<Activate>,
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    slots: Query<&GroupSlot>,
    selected: Query<Entity, With<Selected>>,
) {
    let Some(clicked) =
        slots.get(activate.entity).ok().and_then(|slot| slot.entity)
    else {
        return;
    };
    if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        commands.entity(clicked).try_remove::<Selected>();
        return;
    }
    for entity in &selected {
        if entity != clicked {
            commands.entity(entity).try_remove::<Selected>();
        }
    }
}
