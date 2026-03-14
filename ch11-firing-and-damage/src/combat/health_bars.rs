//! Health bars: a dark background with a colored fill, above every unit that
//! is damaged or selected.

use bevy::prelude::*;

use crate::selection::Selected;
use crate::units::{Health, UnitKind};

const BAR_HEIGHT: f32 = 5.0;
/// How far above the top of the unit's circle the bar floats.
const BAR_MARGIN: f32 = 10.0;
/// Bars are drawn above their unit (relative to it, as children).
const BAR_Z: f32 = 1.0;
const BACKGROUND_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.7);

/// The background of a health bar, a child of the unit. The fill is its
/// child, so hiding the background hides the whole bar.
#[derive(Component)]
struct HealthBar {
    width: f32,
}

#[derive(Component)]
struct HealthBarFill;

/// Health bars above damaged units and structures.
pub fn plugin(app: &mut App) {
    app.add_observer(add_health_bar)
        .add_systems(Update, update_health_bars);
}

/// Observer: every entity that gets [`Health`] gets a bar.
fn add_health_bar(
    add: On<Add<Health>>,
    mut commands: Commands,
    kinds: Query<&UnitKind>,
) {
    let radius = kinds.get(add.entity).map_or(20.0, |kind| kind.radius());
    let width = radius * 2.0;
    commands.entity(add.entity).with_children(|unit| {
        unit.spawn((
            HealthBar { width },
            Sprite::from_color(
                BACKGROUND_COLOR,
                Vec2::new(width + 2.0, BAR_HEIGHT + 2.0),
            ),
            Transform::from_xyz(0.0, radius + BAR_MARGIN, BAR_Z),
            Visibility::Hidden,
        ))
        .with_child((
            HealthBarFill,
            Sprite::from_color(Color::WHITE, Vec2::new(width, BAR_HEIGHT)),
            Transform::from_xyz(0.0, 0.0, 0.1),
        ));
    });
}

fn update_health_bars(
    units: Query<(&Health, &Children, Has<Selected>)>,
    mut bars: Query<(&HealthBar, &mut Visibility, &Children)>,
    mut fills: Query<(&mut Sprite, &mut Transform), With<HealthBarFill>>,
) {
    for (health, children, selected) in &units {
        let fraction = health.fraction();
        for &child in children {
            let Ok((bar, mut visibility, bar_children)) = bars.get_mut(child)
            else {
                continue;
            };
            *visibility = if selected || fraction < 1.0 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            for &fill in bar_children {
                let Ok((mut sprite, mut transform)) = fills.get_mut(fill)
                else {
                    continue;
                };
                let width = bar.width * fraction;
                sprite.custom_size = Some(Vec2::new(width, BAR_HEIGHT));
                // Sprites are centered: shift the fill so it stays aligned
                // to the left edge of the bar as it shrinks.
                transform.translation.x = (width - bar.width) / 2.0;
                sprite.color = health_color(fraction);
            }
        }
    }
}

/// Green when healthy, yellow at half health, red when nearly dead.
fn health_color(fraction: f32) -> Color {
    let red = Color::srgb(0.9, 0.15, 0.1);
    let yellow = Color::srgb(0.95, 0.85, 0.1);
    let green = Color::srgb(0.2, 0.85, 0.25);
    if fraction > 0.5 {
        yellow.mix(&green, (fraction - 0.5) * 2.0)
    } else {
        red.mix(&yellow, fraction * 2.0)
    }
}
