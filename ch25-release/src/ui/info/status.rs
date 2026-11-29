//! The status lines of a single selected entity: what it is doing, and
//! what it can do.

use crate::economy::{HarvestStep, Harvester};
use crate::orders::Order;
use crate::stats::Stats;
use crate::structures::{Producer, StructureKind, UnderConstruction};
use crate::ui::card::weapon_line;
use crate::units::Weapon;

/// The components the status lines are made from.
pub type StatusSource<'a> = (
    Option<&'a StructureKind>,
    Option<&'a UnderConstruction>,
    Option<&'a Producer>,
    Option<&'a Order>,
    Option<&'a Harvester>,
    Option<&'a Weapon>,
);

/// The lines of text, and whether the entity waits for supply.
pub fn status_lines(source: StatusSource, stats: &Stats) -> (String, bool) {
    let (structure, construction, producer, order, harvester, weapon) = source;
    let mut lines = Vec::new();
    let mut waiting = false;
    if let (Some(construction), Some(kind)) = (construction, structure) {
        lines.push(construction_line(construction, *kind, stats));
    } else if let Some(producer) = producer {
        let (line, blocked) = production_line(producer, stats);
        waiting = blocked;
        lines.push(line);
    } else if let Some(order) = order {
        lines.push(order_line(order, harvester));
    }
    if let Some(weapon) = weapon {
        lines.push(weapon_line(&weapon.stats));
    }
    (lines.join("\n"), waiting)
}

/// "Under construction: 40%".
fn construction_line(
    construction: &UnderConstruction,
    kind: StructureKind,
    stats: &Stats,
) -> String {
    let percent = construction.progress / stats.structure(kind).build_time;
    format!("Under construction: {:.0}%", (percent * 100.0).min(100.0))
}

/// "Training: Worker 45% (then 2 more)", or why nothing is happening. The
/// flag is true when the structure waits for supply.
fn production_line(producer: &Producer, stats: &Stats) -> (String, bool) {
    let Some(&unit) = producer.queue.front() else {
        return ("Idle".to_string(), false);
    };
    if !producer.started {
        return (format!("Waiting for supply: {}", unit.name()), true);
    }
    let percent = producer.progress / stats.unit(unit).build_time * 100.0;
    let mut line =
        format!("Training: {} {:.0}%", unit.name(), percent.min(100.0));
    if producer.queue.len() > 1 {
        line += &format!(" (then {} more)", producer.queue.len() - 1);
    }
    (line, false)
}

/// What a unit is doing, in a few words.
fn order_line(order: &Order, harvester: Option<&Harvester>) -> String {
    match (order, harvester) {
        (Order::Idle, _) => "Idle".to_string(),
        (Order::Move, _) => "Moving".to_string(),
        (Order::AttackMove { .. }, _) => "Attack-moving".to_string(),
        (Order::Attack(_), _) => "Attacking".to_string(),
        (Order::Build(_), _) => "Building".to_string(),
        (Order::Harvest(_), Some(harvester)) => {
            let doing = match harvester.step {
                HarvestStep::ToDeposit => "going to the crystals",
                HarvestStep::Gathering { .. } => "gathering",
                HarvestStep::ToDropOff => "carrying crystals home",
            };
            format!("Harvesting: {doing}")
        }
        (Order::Harvest(_), None) => "Harvesting".to_string(),
    }
}
