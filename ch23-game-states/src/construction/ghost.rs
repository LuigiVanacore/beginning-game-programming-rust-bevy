//! The ghost: a translucent copy of the structure being placed, following
//! the cursor, green where it fits and red where it doesn't.

use bevy::prelude::*;

use super::{Bodies, anchor_under_cursor, bodies, can_place};
use crate::TILE_SIZE;
use crate::atlas::SpriteAtlas;
use crate::camera::WorldCursor;
use crate::game_state::{GameState, InMatch};
use crate::map::Grid;
use crate::orders::CommandMode;
use crate::structures::{Footprint, STRUCTURE_Z, StructureKind};

const VALID_COLOR: Color = Color::srgba(0.4, 1.0, 0.4, 0.6);
const INVALID_COLOR: Color = Color::srgba(1.0, 0.3, 0.3, 0.6);

/// The translucent structure that follows the cursor in placement mode.
#[derive(Component)]
#[require(InMatch = DespawnOnExit(GameState::Match))]
pub struct PlacementGhost;

/// Shows the ghost while placing, green or red, and removes it after.
pub(super) fn update_ghost(
    mut commands: Commands,
    mode: Res<CommandMode>,
    world_cursor: Res<WorldCursor>,
    grid: Res<Grid>,
    atlas: Res<SpriteAtlas>,
    mut ghost: Query<
        (Entity, &mut Transform, &mut Sprite),
        With<PlacementGhost>,
    >,
    units: Bodies,
    mut ghost_kind: Local<Option<StructureKind>>,
) {
    let placing = match *mode {
        CommandMode::Place(kind) => world_cursor.0.map(|cursor| (kind, cursor)),
        _ => None,
    };
    let Some((kind, cursor)) = placing else {
        despawn_ghosts(&mut commands, &ghost);
        *ghost_kind = None;
        return;
    };
    let anchor = anchor_under_cursor(cursor, kind.size());
    let color = if can_place(&grid, anchor, kind.size(), &bodies(&units)) {
        VALID_COLOR
    } else {
        INVALID_COLOR
    };
    let position = Footprint::of(kind, anchor)
        .center()
        .extend(STRUCTURE_Z + 2.0);
    match ghost.single_mut() {
        Ok((_, mut transform, mut sprite)) if *ghost_kind == Some(kind) => {
            transform.translation = position;
            sprite.color = color;
        }
        _ => {
            // No ghost yet, or one of another structure: make a new one.
            despawn_ghosts(&mut commands, &ghost);
            spawn_ghost(&mut commands, &atlas, kind, position, color);
            *ghost_kind = Some(kind);
        }
    }
}

fn despawn_ghosts(
    commands: &mut Commands,
    ghost: &Query<(Entity, &mut Transform, &mut Sprite), With<PlacementGhost>>,
) {
    for (entity, ..) in ghost {
        commands.entity(entity).despawn();
    }
}

fn spawn_ghost(
    commands: &mut Commands,
    atlas: &SpriteAtlas,
    kind: StructureKind,
    position: Vec3,
    color: Color,
) {
    let width = kind.size().x as f32 * TILE_SIZE;
    let mut sprite = atlas.sprite(kind.sprite().index(), width);
    sprite.color = color;
    commands.spawn((
        PlacementGhost,
        sprite,
        Transform::from_translation(position),
    ));
}
