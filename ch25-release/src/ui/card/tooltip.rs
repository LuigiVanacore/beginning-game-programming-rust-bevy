//! The tooltip above the card: the details of the button under the cursor.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use super::CardButton;
use crate::TILE_SIZE;
use crate::camera::BOTTOM_PANEL_HEIGHT;
use crate::orders::CommandCard;
use crate::stats::{StructureStats, UnitStats};
use crate::structures::StructureKind;
use crate::ui::theme::{
    BORDER_COLOR, FONT_SIZE, GAP, PADDING, PANEL_COLOR, TEXT_COLOR, label,
};
use crate::units::{UnitKind, WeaponStats};

const TOOLTIP_WIDTH: f32 = 280.0;

/// The box that shows the tooltip of the button under the cursor.
#[derive(Component)]
pub struct Tooltip;

/// The text of the tooltip.
#[derive(Component)]
pub struct TooltipText;

/// The tooltip box, above the card. Hidden until the cursor rests on a
/// button.
pub fn tooltip() -> impl Bundle {
    (
        Tooltip,
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(PADDING),
            bottom: Val::Px(BOTTOM_PANEL_HEIGHT + GAP),
            width: Val::Px(TOOLTIP_WIDTH),
            padding: UiRect::all(Val::Px(PADDING)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(3.0)),
            ..default()
        },
        BackgroundColor(PANEL_COLOR),
        BorderColor::all(BORDER_COLOR),
        Visibility::Hidden,
        children![(label("", FONT_SIZE - 1.0, TEXT_COLOR), TooltipText)],
    )
}

/// Shows the tooltip of the button under the cursor, if any.
pub fn update_tooltip(
    card: Res<CommandCard>,
    buttons: Query<(&CardButton, &Hovered, &InheritedVisibility)>,
    tooltip: Single<&mut Visibility, With<Tooltip>>,
    mut text: Single<&mut Text, With<TooltipText>>,
) {
    let hovered = buttons
        .iter()
        .filter(|(_, hovered, visible)| hovered.get() && visible.get())
        .find_map(|(button, ..)| card.slots[button.0].as_ref());
    let mut visibility = tooltip.into_inner();
    match hovered {
        Some(action) => {
            text.set_if_neq(Text::new(action.tooltip.clone()));
            visibility.set_if_neq(Visibility::Inherited);
        }
        None => {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

/// "Trooper [Q]", its cost, supply and time, its weapon, and what it needs.
pub fn unit_tooltip(
    slot: usize,
    unit: UnitKind,
    unit_stats: &UnitStats,
    missing: Option<StructureKind>,
) -> String {
    let mut tooltip = format!(
        "{} [{}]\n{} crystals, {} supply, {:.0} s",
        unit.name(),
        CommandCard::key_name(slot),
        unit_stats.cost,
        unit_stats.supply,
        unit_stats.build_time
    );
    if let Some(weapon) = &unit_stats.weapon {
        tooltip += &format!("\n{}", weapon_line(weapon));
    }
    if let Some(required) = missing {
        tooltip += &format!("\nNeeds a {}", required.name());
    }
    tooltip
}

/// "Barracks [W]", its cost, time and health, and what it provides.
pub fn structure_tooltip(
    slot: usize,
    structure: StructureKind,
    structure_stats: &StructureStats,
) -> String {
    let mut tooltip = format!(
        "{} [{}]\n{} crystals, {:.0} s, {} health",
        structure.name(),
        CommandCard::key_name(slot),
        structure_stats.cost,
        structure_stats.build_time,
        structure_stats.health
    );
    if structure_stats.supply > 0 {
        tooltip += &format!("\nProvides {} supply", structure_stats.supply);
    }
    if !structure_stats.produces.is_empty() {
        let names: Vec<&str> = structure_stats
            .produces
            .iter()
            .map(|unit| unit.name())
            .collect();
        tooltip += &format!("\nTrains {}", names.join(", "));
    }
    tooltip
}

/// The tooltip of a command without a cost: "Stop [S]" and a description.
pub fn command_tooltip(label: &str, slot: usize, description: &str) -> String {
    format!("{label} [{}]\n{description}", CommandCard::key_name(slot))
}

/// A weapon in one line: "Damage 12, range 5.0 tiles".
pub fn weapon_line(weapon: &WeaponStats) -> String {
    format!(
        "Damage {:.0}, range {:.1} tiles",
        weapon.damage,
        weapon.range / TILE_SIZE
    )
}
