//! The production queue of a selected structure: one picture per queued
//! unit, the first with its progress. A click cancels that unit.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::{icon, picture_button, set_icon, set_shown, set_width};
use crate::atlas::SpriteAtlas;
use crate::orders::PlayerCommand;
use crate::selection::Selected;
use crate::stats::Stats;
use crate::structures::Producer;
use crate::ui::theme::{BAR_BACK_COLOR, GAP, PROGRESS_COLOR};
use crate::units::{PLAYER_TEAM, Team};

/// The places in the production queue shown, as many as a queue can hold.
const QUEUE_SLOTS: usize = 5;
const QUEUE_ICON_SIZE: f32 = 38.0;

/// A place in the production queue, with its index.
#[derive(Component)]
pub struct QueueSlot(usize);

/// The picture inside a [`QueueSlot`].
#[derive(Component)]
pub struct QueueIcon;

/// The progress fill of the first slot: the unit in training.
#[derive(Component)]
pub struct QueueProgress;

/// The row of queue slots.
pub fn queue_row(atlas: &SpriteAtlas) -> impl Bundle {
    let slots: Vec<_> = (0..QUEUE_SLOTS)
        .map(|index| queue_slot(atlas, index))
        .collect();
    (
        Node {
            column_gap: Val::Px(GAP),
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        },
        Children::spawn(SpawnIter(slots.into_iter())),
    )
}

fn queue_slot(atlas: &SpriteAtlas, index: usize) -> impl Bundle {
    (
        picture_button(QueueSlot(index)),
        children![icon(atlas, QUEUE_ICON_SIZE, QueueIcon), progress_bar(index)],
    )
}

/// Only the first slot shows progress; the others keep an empty bar,
/// hidden, so all slots have the same height.
fn progress_bar(index: usize) -> impl Bundle {
    let first = index == 0;
    let fill = (
        Node {
            width: Val::Percent(0.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(PROGRESS_COLOR),
    );
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(3.0),
            ..default()
        },
        BackgroundColor(BAR_BACK_COLOR),
        if first {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        },
        Children::spawn(SpawnWith(move |parent: &mut ChildSpawner| {
            let mut fill = parent.spawn(fill);
            if first {
                fill.insert(QueueProgress);
            }
        })),
    )
}

/// Shows the queued units of the player's selected structure, and the
/// progress of the first.
pub fn update_queue(
    stats: Option<Res<Stats>>,
    selected: Query<(&Team, Option<&Producer>), With<Selected>>,
    mut slots: Query<(&QueueSlot, &mut Visibility, &Children)>,
    mut icons: Query<&mut ImageNode, With<QueueIcon>>,
    mut progress: Single<&mut Node, With<QueueProgress>>,
) {
    let (Some(stats), Ok((team, producer))) = (stats, selected.single()) else {
        return;
    };
    let producer = producer.filter(|_| *team == PLAYER_TEAM);
    let queue = producer.map(|producer| &producer.queue);
    for (slot, mut visibility, children) in &mut slots {
        let queued = queue.and_then(|queue| queue.get(slot.0));
        set_shown(&mut visibility, queued.is_some());
        let Some(unit) = queued else {
            continue;
        };
        let index = unit.sprite().index(team.color());
        for &child in children {
            if let Ok(mut image) = icons.get_mut(child) {
                set_icon(&mut image, index);
            }
        }
    }
    set_width(&mut progress, front_progress(producer, &stats));
}

/// How far the unit in training is, from 0 to 1.
fn front_progress(producer: Option<&Producer>, stats: &Stats) -> f32 {
    producer
        .and_then(|producer| {
            let unit = producer.queue.front()?;
            producer
                .started
                .then(|| producer.progress / stats.unit(*unit).build_time)
        })
        .unwrap_or(0.0)
}

/// Observer: a click on a queued unit cancels it.
pub fn press_queue_slot(
    activate: On<Activate>,
    slots: Query<&QueueSlot>,
    producers: Query<(Entity, &Team), (With<Selected>, With<Producer>)>,
    mut player_commands: MessageWriter<PlayerCommand>,
) {
    let Ok(slot) = slots.get(activate.entity) else {
        return;
    };
    if let Ok((structure, team)) = producers.single()
        && *team == PLAYER_TEAM
    {
        player_commands.write(PlayerCommand::CancelQueued {
            structure,
            index: slot.0,
        });
    }
}
