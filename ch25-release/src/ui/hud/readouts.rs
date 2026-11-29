//! The numbers of the top bar: the clock, the crystals and their income,
//! the supply and the workers. One small system per readout.

use std::collections::VecDeque;

use bevy::prelude::*;

use super::{ClockText, CrystalsText, IncomeText, SupplyText, WorkersText};
use crate::economy::{Supply, Treasury};
use crate::orders::Order;
use crate::ui::theme::{TEXT_COLOR, WARNING_COLOR};
use crate::units::{PLAYER_TEAM, Team, UnitKind};

/// The income shown is what came in over this many seconds, per minute.
const INCOME_WINDOW: f32 = 60.0;

/// Seconds of play since the match started: it stops during a pause.
#[derive(Resource, Default)]
pub struct MatchClock(pub f32);

/// The player's crystals on the last frame, and the gains since then, to
/// show an income. Spending is not a loss of income, so only gains count.
#[derive(Resource, Default)]
pub struct Income {
    last: Option<u32>,
    gains: VecDeque<(f32, u32)>,
}

impl Income {
    /// Notes the crystals at time `now`, and returns the gains of the last
    /// `INCOME_WINDOW` seconds.
    fn record(&mut self, now: f32, crystals: u32) -> u32 {
        if let Some(last) = self.last
            && crystals > last
        {
            self.gains.push_back((now, crystals - last));
        }
        self.last = Some(crystals);
        while self
            .gains
            .front()
            .is_some_and(|(time, _)| now - time > INCOME_WINDOW)
        {
            self.gains.pop_front();
        }
        self.gains.iter().map(|(_, amount)| amount).sum()
    }
}

/// Starts the clock and the income from zero for a new match.
pub fn reset_top_bar(mut commands: Commands) {
    commands.insert_resource(MatchClock::default());
    commands.insert_resource(Income::default());
}

/// Advances the clock while the match runs.
pub fn tick_clock(time: Res<Time>, mut clock: ResMut<MatchClock>) {
    clock.0 += time.delta_secs();
}

/// "04:12".
pub fn update_clock(
    clock: Res<MatchClock>,
    mut text: Single<&mut Text, With<ClockText>>,
) {
    let seconds = clock.0 as u32;
    let wanted = format!("{:02}:{:02}", seconds / 60, seconds % 60);
    text.set_if_neq(Text::new(wanted));
}

/// "Crystals 350" and "+120/min".
pub fn update_crystals(
    clock: Res<MatchClock>,
    mut income: ResMut<Income>,
    treasury: Option<Res<Treasury>>,
    mut crystals_text: Single<&mut Text, With<CrystalsText>>,
    mut income_text: Single<
        &mut Text,
        (With<IncomeText>, Without<CrystalsText>),
    >,
) {
    let Some(treasury) = treasury else {
        return;
    };
    let crystals = treasury.crystals(PLAYER_TEAM);
    let per_minute = income.record(clock.0, crystals);
    crystals_text.set_if_neq(Text::new(format!("Crystals {crystals}")));
    income_text.set_if_neq(Text::new(format!("+{per_minute}/min")));
}

/// "Supply 18/30", in red when full: the player must build a generator.
pub fn update_supply(
    supply: Res<Supply>,
    text: Single<(&mut Text, &mut TextColor), With<SupplyText>>,
) {
    let (used, limit) = (supply.used(PLAYER_TEAM), supply.limit(PLAYER_TEAM));
    let (mut text, mut color) = text.into_inner();
    text.set_if_neq(Text::new(format!("Supply {used}/{limit}")));
    let wanted = if used >= limit {
        WARNING_COLOR
    } else {
        TEXT_COLOR
    };
    color.set_if_neq(TextColor(wanted));
}

/// "Workers 6 (2 idle)".
pub fn update_workers(
    workers: Query<(&Team, &UnitKind, &Order)>,
    mut text: Single<&mut Text, With<WorkersText>>,
) {
    let (total, idle) = workers
        .iter()
        .filter(|(team, kind, _)| {
            **team == PLAYER_TEAM && **kind == UnitKind::Worker
        })
        .fold((0, 0), |(total, idle), (.., order)| {
            (total + 1, idle + usize::from(*order == Order::Idle))
        });
    text.set_if_neq(Text::new(format!("Workers {total} ({idle} idle)")));
}
