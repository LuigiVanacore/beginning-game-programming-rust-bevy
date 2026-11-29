//! Polish: things that make the game feel better without changing the rules.
//!
//! - shadows under the units;
//! - debris flying out of every death;
//! - a camera shake when a structure blows up;
//! - sounds, generated in code: the art pack has no audio, and Bevy's
//!   `Pitch` source plays a pure tone of any frequency. Real sound files
//!   (for example Kenney's CC0 "Sci-fi Sounds") can replace them later
//!   without touching the systems.

mod debris;
mod shake;

use std::time::Duration;

use bevy::audio::{Pitch, Volume};
use bevy::prelude::*;

use crate::camera::CameraSystems;
use crate::combat::{Died, Projectile};
use crate::game_state::GameState;
use crate::units::{Body, Locomotion};

const SHADOW_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.28);
const DEBRIS_COLOR: Color = Color::srgb(0.25, 0.22, 0.2);
/// Shots don't play more often than this, or a battle becomes noise.
const MIN_SECONDS_BETWEEN_SHOTS: f32 = 0.07;

#[derive(Resource)]
struct EffectHandles {
    shadow_mesh: Handle<Mesh>,
    shadow_material: Handle<ColorMaterial>,
    debris_mesh: Handle<Mesh>,
    debris_material: Handle<ColorMaterial>,
    shot_sound: Handle<Pitch>,
    explosion_sound: Handle<Pitch>,
}

impl FromWorld for EffectHandles {
    fn from_world(world: &mut World) -> Self {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        // Unit shapes, scaled by each user.
        let shadow_mesh = meshes.add(Ellipse::new(1.0, 0.45));
        let debris_mesh = meshes.add(Rectangle::new(1.0, 1.0));
        let mut materials = world.resource_mut::<Assets<ColorMaterial>>();
        let shadow_material = materials.add(SHADOW_COLOR);
        let debris_material = materials.add(DEBRIS_COLOR);
        let mut sounds = world.resource_mut::<Assets<Pitch>>();
        EffectHandles {
            shadow_mesh,
            shadow_material,
            debris_mesh,
            debris_material,
            // A short, high blip for a shot, a longer low tone for a death.
            shot_sound: sounds
                .add(Pitch::new(880.0, Duration::from_millis(30))),
            explosion_sound: sounds
                .add(Pitch::new(110.0, Duration::from_millis(180))),
        }
    }
}

/// Shadows, debris, camera shake and sounds.
pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EffectHandles>()
            .init_resource::<shake::Shake>()
            .add_observer(add_shadow)
            .add_systems(Update, shake::remove_shake.before(CameraSystems))
            .add_systems(OnExit(GameState::Match), shake::stop_shake)
            .add_systems(
                Update,
                (
                    debris::scatter_debris,
                    shake::shake_on_big_deaths,
                    play_explosions,
                    play_shots,
                    debris::move_debris,
                    shake::apply_shake.after(CameraSystems),
                )
                    .run_if(in_state(GameState::Match)),
            );
    }
}

/// Observer: every unit gets a soft shadow under its feet.
fn add_shadow(
    add: On<Add<Locomotion>>,
    mut commands: Commands,
    handles: Res<EffectHandles>,
    bodies: Query<&Body>,
) {
    let radius = bodies.get(add.entity).map_or(16.0, |body| body.radius);
    commands.entity(add.entity).with_child((
        Mesh2d(handles.shadow_mesh.clone()),
        MeshMaterial2d(handles.shadow_material.clone()),
        Transform::from_xyz(0.0, -radius * 0.55, -0.7)
            .with_scale(Vec3::splat(radius)),
    ));
}

/// A low tone for every death.
fn play_explosions(
    mut commands: Commands,
    mut deaths: MessageReader<Died>,
    handles: Res<EffectHandles>,
) {
    for _ in deaths.read() {
        commands.spawn((
            AudioPlayer(handles.explosion_sound.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.15)),
        ));
    }
}

/// A short blip when shots are fired, not too often.
fn play_shots(
    mut commands: Commands,
    time: Res<Time>,
    mut since_last: Local<f32>,
    handles: Res<EffectHandles>,
    new_shots: Query<(), Added<Projectile>>,
) {
    *since_last += time.delta_secs();
    if new_shots.is_empty() || *since_last < MIN_SECONDS_BETWEEN_SHOTS {
        return;
    }
    *since_last = 0.0;
    commands.spawn((
        AudioPlayer(handles.shot_sound.clone()),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.05)),
    ));
}
