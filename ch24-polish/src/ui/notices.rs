//! Short messages for the player, in the middle of the screen just above the
//! bottom panel: why a command was refused, and the events that need their
//! attention (an attack, a supply block). Each one fades out after a few
//! seconds; a new one replaces it.

use bevy::prelude::*;

use super::theme::{FONT_SIZE, GAP, PANEL_COLOR, WARNING_COLOR, label};
use crate::camera::BOTTOM_PANEL_HEIGHT;
use crate::combat::Hit;
use crate::economy::Supply;
use crate::game_state::GameState;
use crate::orders::Notice;
use crate::stats::Stats;
use crate::structures::{Producer, StructureKind};
use crate::units::{PLAYER_TEAM, Team};

/// How long a notice stays on screen, in seconds.
const NOTICE_SECONDS: f32 = 3.0;
/// How long a notice takes to fade out, at the end of its time.
const FADE_SECONDS: f32 = 1.0;
/// The same warning about an attack is not repeated sooner than this.
const ATTACK_WARNING_SECONDS: f32 = 15.0;

/// The text of the notice.
#[derive(Component)]
pub struct NoticeText;

/// The dark box behind the notice, so it reads over any ground.
#[derive(Component)]
pub struct NoticeBox;

/// The line of notices, for the interface's root.
pub fn notice_line() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            bottom: Val::Px(BOTTOM_PANEL_HEIGHT + GAP),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            NoticeBox,
            Node {
                padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
                border_radius: BorderRadius::all(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(PANEL_COLOR.with_alpha(0.0)),
            children![(
                label("", FONT_SIZE + 2.0, WARNING_COLOR.with_alpha(0.0)),
                NoticeText
            )],
        )],
    )
}

/// The notices and the events that raise them.
pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        ((warn_of_attacks, warn_of_supply_block), show_notices)
            .chain()
            .run_if(in_state(GameState::Match)),
    );
}

/// A notice when the player's units or structures take hits, not repeated
/// for a while.
fn warn_of_attacks(
    time: Res<Time>,
    mut hits: MessageReader<Hit>,
    mut notices: MessageWriter<Notice>,
    teams: Query<(&Team, Has<StructureKind>)>,
    mut last_attack: Local<Option<f32>>,
) {
    let now = time.elapsed_secs();
    let attacked = hits
        .read()
        .filter_map(|hit| teams.get(hit.target).ok())
        .filter(|(team, _)| **team == PLAYER_TEAM)
        .map(|(_, structure)| structure)
        // A structure under attack is the more urgent news.
        .max();
    if let Some(structure) = attacked
        && last_attack.is_none_or(|last| now - last > ATTACK_WARNING_SECONDS)
    {
        *last_attack = Some(now);
        let news = if structure {
            "Your base is under attack"
        } else {
            "Your units are under attack"
        };
        notices.write(Notice(news.to_string()));
    }
}

/// A notice when production stops for supply: once, not every frame. A
/// unit that just entered the queue starts on the next frame: only a unit
/// too big for the free supply is blocked.
fn warn_of_supply_block(
    stats: Option<Res<Stats>>,
    supply: Res<Supply>,
    mut notices: MessageWriter<Notice>,
    producers: Query<(&Team, &Producer)>,
    mut was_blocked: Local<bool>,
) {
    let Some(stats) = stats else {
        return;
    };
    let free = supply.free(PLAYER_TEAM);
    let blocked = producers.iter().any(|(team, producer)| {
        *team == PLAYER_TEAM
            && !producer.started
            && producer
                .queue
                .front()
                .is_some_and(|unit| stats.unit(*unit).supply > free)
    });
    if blocked && !*was_blocked {
        notices.write(Notice("Supply blocked: build a generator".to_string()));
    }
    *was_blocked = blocked;
}

/// Shows the latest notice, and fades it out when its time is up.
fn show_notices(
    time: Res<Time<Real>>,
    mut notices: MessageReader<Notice>,
    text: Single<(&mut Text, &mut TextColor), With<NoticeText>>,
    mut background: Single<&mut BackgroundColor, With<NoticeBox>>,
    mut age: Local<f32>,
) {
    let (mut text, mut color) = text.into_inner();
    if let Some(notice) = notices.read().last() {
        text.set_if_neq(Text::new(notice.0.clone()));
        *age = 0.0;
    } else {
        *age += time.delta_secs();
    }
    let alpha = ((NOTICE_SECONDS - *age) / FADE_SECONDS).clamp(0.0, 1.0);
    // An empty text before the first notice: nothing to show.
    let alpha = if text.0.is_empty() { 0.0 } else { alpha };
    color.set_if_neq(TextColor(WARNING_COLOR.with_alpha(alpha)));
    background.set_if_neq(BackgroundColor(PANEL_COLOR.with_alpha(alpha * 0.9)));
}
