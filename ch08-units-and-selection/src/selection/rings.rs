//! The ring drawn under every selected unit, added and removed by observers
//! wherever the selection changes.

use bevy::prelude::*;

use super::{SELECTION_COLOR, Selected};
use crate::units::UnitKind;

/// The selection rings are drawn just below their unit.
const RING_Z: f32 = -0.5;

/// Marks the ring drawn under a selected unit, a child of the unit.
#[derive(Component)]
pub(super) struct SelectionRing;

/// The mesh and the material shared by every selection ring.
#[derive(Resource)]
pub(super) struct RingAssets {
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
}

impl FromWorld for RingAssets {
    fn from_world(world: &mut World) -> Self {
        // A ring of radius 1: each unit scales it to its own size.
        let mesh = world
            .resource_mut::<Assets<Mesh>>()
            .add(Annulus::new(0.85, 1.0));
        let material = world
            .resource_mut::<Assets<ColorMaterial>>()
            .add(SELECTION_COLOR);
        RingAssets { mesh, material }
    }
}

/// Observer: runs every time a unit gets the [`Selected`] component, wherever
/// it comes from (a click, a box, a control group).
pub(super) fn add_selection_ring(
    add: On<Add<Selected>>,
    mut commands: Commands,
    rings: Res<RingAssets>,
    kinds: Query<&UnitKind>,
) {
    let radius = kinds.get(add.entity).map_or(20.0, |kind| kind.radius());
    commands.entity(add.entity).with_child((
        SelectionRing,
        Mesh2d(rings.mesh.clone()),
        MeshMaterial2d(rings.material.clone()),
        Transform::from_xyz(0.0, 0.0, RING_Z).with_scale(Vec3::splat(radius)),
    ));
}

/// Observer: removes the ring when a unit loses [`Selected`].
pub(super) fn remove_selection_ring(
    remove: On<Remove<Selected>>,
    mut commands: Commands,
    children: Query<&Children>,
    rings: Query<(), With<SelectionRing>>,
) {
    let Ok(children) = children.get(remove.entity) else {
        return;
    };
    for &child in children {
        if rings.contains(child) {
            // The unit may be despawning together with its children.
            commands.entity(child).try_despawn();
        }
    }
}
