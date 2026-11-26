//! What the player sees: the sight of their units and structures reveals
//! the fog, and enemies and effects under it are hidden.

use bevy::prelude::*;

use super::{Fog, STRUCTURE_SIGHT, UNIT_SIGHT, UPDATE_SECONDS, overlay};
use crate::TILE_SIZE;
use crate::combat::{Explosion, NOTICE_DISTANCE, Projectile};
use crate::map::Grid;
use crate::structures::StructureKind;
use crate::units::{Locomotion, PLAYER_TEAM, Team, Weapon};

/// Everything that the fog may hide: position, team, visibility, and
/// whether it is a structure.
type Others<'w, 's> = Query<
    'w,
    's,
    (
        &'static Transform,
        &'static Team,
        &'static mut Visibility,
        Has<StructureKind>,
    ),
>;

/// Recomputes the fog a few times per second, redraws it, and hides the
/// enemies it covers.
pub(super) fn update_fog(
    time: Res<Time>,
    mut elapsed: Local<f32>,
    grid: Res<Grid>,
    mut fog: ResMut<Fog>,
    mut images: ResMut<Assets<Image>>,
    eyes: Query<(&Transform, &Team, Has<Locomotion>, Option<&Weapon>)>,
    mut others: Others,
) {
    *elapsed += time.delta_secs();
    if *elapsed < UPDATE_SECONDS {
        return;
    }
    *elapsed = 0.0;

    fog.visible.fill(false);
    for (transform, team, mobile, weapon) in &eyes {
        if *team == PLAYER_TEAM {
            let position = transform.translation.truncate();
            fog.reveal(&grid, position, sight(mobile, weapon));
        }
    }
    overlay::paint(&fog, &mut images);
    hide_enemies(&grid, &fog, &mut others);
}

/// Enemies under the fog disappear; their children (bars, rings) too. A
/// structure stays once explored: it can't move away.
fn hide_enemies(grid: &Grid, fog: &Fog, others: &mut Others) {
    for (transform, team, mut visibility, structure) in others {
        if *team == PLAYER_TEAM {
            continue;
        }
        let Some(cell) = grid.world_to_cell(transform.translation.truncate())
        else {
            continue;
        };
        let seen = if structure {
            fog.is_explored(cell)
        } else {
            fog.is_visible(cell)
        };
        show(&mut visibility, seen);
    }
}

/// How far something sees. Nobody notices or shoots an enemy they can't
/// see: the sight covers the reach of `choose_targets`, plus a cell for the
/// enemy's size.
fn sight(mobile: bool, weapon: Option<&Weapon>) -> f32 {
    let base = if mobile { UNIT_SIGHT } else { STRUCTURE_SIGHT };
    let notice = if mobile { NOTICE_DISTANCE } else { 0.0 };
    weapon.map_or(base, |weapon| {
        base.max(weapon.stats.range + notice + TILE_SIZE)
    })
}

/// Shots and explosions out of sight are hidden too: they would give away a
/// fight the player can't see. Every frame, since a shot lives a few frames.
pub(super) fn hide_effects(
    fog: Res<Fog>,
    grid: Res<Grid>,
    mut effects: Query<
        (&Transform, &mut Visibility),
        Or<(With<Projectile>, With<Explosion>)>,
    >,
) {
    for (transform, mut visibility) in &mut effects {
        let seen = grid
            .world_to_cell(transform.translation.truncate())
            .is_some_and(|cell| fog.is_visible(cell));
        show(&mut visibility, seen);
    }
}

fn show(visibility: &mut Mut<Visibility>, seen: bool) {
    visibility.set_if_neq(if seen {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}
