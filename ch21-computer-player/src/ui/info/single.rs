//! The view of a single selected entity: picture, name, health and status,
//! with the production queue below.

use bevy::prelude::*;

use super::status::{StatusSource, status_lines};
use super::{icon, icon_index, queue, set_icon, set_width};
use crate::atlas::SpriteAtlas;
use crate::selection::Selected;
use crate::stats::Stats;
use crate::structures::StructureKind;
use crate::ui::theme::{
    BAR_BACK_COLOR, DIM_TEXT_COLOR, FONT_SIZE, GAP, SMALL_FONT_SIZE,
    TEXT_COLOR, TITLE_FONT_SIZE, WARNING_COLOR, bar, health_color, label,
};
use crate::units::{Health, PLAYER_TEAM, Team, UnitKind};

const PORTRAIT_SIZE: f32 = 76.0;

/// The view of a single selected entity.
#[derive(Component)]
pub struct SingleView;

#[derive(Component)]
pub struct Portrait;

#[derive(Component)]
pub struct NameText;

#[derive(Component)]
pub struct HealthFill;

#[derive(Component)]
pub struct HealthText;

#[derive(Component)]
pub struct StatusText;

/// The picture on the left, the details on the right.
pub fn single_view(atlas: &SpriteAtlas) -> impl Bundle {
    (
        SingleView,
        Node {
            display: Display::None,
            width: Val::Percent(100.0),
            column_gap: Val::Px(12.0),
            padding: UiRect::all(Val::Px(GAP)),
            ..default()
        },
        children![portrait(atlas), details(atlas)],
    )
}

fn portrait(atlas: &SpriteAtlas) -> impl Bundle {
    (
        Node {
            padding: UiRect::all(Val::Px(4.0)),
            align_self: AlignSelf::FlexStart,
            ..default()
        },
        BackgroundColor(BAR_BACK_COLOR),
        children![icon(atlas, PORTRAIT_SIZE, Portrait)],
    )
}

fn details(atlas: &SpriteAtlas) -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            flex_grow: 1.0,
            row_gap: Val::Px(4.0),
            ..default()
        },
        children![
            (label("", TITLE_FONT_SIZE, TEXT_COLOR), NameText),
            (
                Node {
                    width: Val::Px(220.0),
                    ..default()
                },
                children![bar(8.0, HealthFill, health_color(1.0))],
            ),
            (label("", SMALL_FONT_SIZE, DIM_TEXT_COLOR), HealthText),
            (label("", FONT_SIZE, TEXT_COLOR), StatusText),
            queue::queue_row(atlas),
        ],
    )
}

/// The picture and the name, with "(enemy)" for the other team.
pub fn update_identity(
    selected: Query<
        (&Team, Option<&UnitKind>, Option<&StructureKind>),
        With<Selected>,
    >,
    mut portrait: Single<&mut ImageNode, With<Portrait>>,
    mut name_text: Single<&mut Text, With<NameText>>,
) {
    let Ok((team, unit, structure)) = selected.single() else {
        return;
    };
    set_icon(&mut portrait, icon_index(*team, unit, structure));
    let mut title = unit
        .map(|unit| unit.name())
        .or(structure.map(|structure| structure.name()))
        .unwrap_or("?")
        .to_string();
    if *team != PLAYER_TEAM {
        title += " (enemy)";
    }
    name_text.set_if_neq(Text::new(title));
}

/// The health bar, colored by how much is left, and the numbers.
pub fn update_health(
    selected: Query<&Health, With<Selected>>,
    fill: Single<(&mut Node, &mut BackgroundColor), With<HealthFill>>,
    mut text: Single<&mut Text, With<HealthText>>,
) {
    let Ok(health) = selected.single() else {
        return;
    };
    let fraction = health.fraction();
    let (mut node, mut color) = fill.into_inner();
    set_width(&mut node, fraction);
    color.set_if_neq(BackgroundColor(health_color(fraction)));
    text.set_if_neq(Text::new(format!(
        "{}/{} health",
        health.current, health.max
    )));
}

/// What the entity is doing, in red when it waits for supply.
pub fn update_status(
    stats: Option<Res<Stats>>,
    selected: Query<StatusSource, With<Selected>>,
    status: Single<(&mut Text, &mut TextColor), With<StatusText>>,
) {
    let (Some(stats), Ok(source)) = (stats, selected.single()) else {
        return;
    };
    let (lines, waiting) = status_lines(source, &stats);
    let (mut text, mut color) = status.into_inner();
    text.set_if_neq(Text::new(lines));
    let wanted = if waiting { WARNING_COLOR } else { TEXT_COLOR };
    color.set_if_neq(TextColor(wanted));
}
