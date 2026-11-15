//! Checks that a match cleans up after itself: it starts a match, restarts
//! it a few times ("Play again"), and logs how many entities exist each
//! time. The counts must not grow.
//!
//! cargo run --example restart

use bevy::prelude::*;
use dustfall::GamePlugins;
use dustfall::game_state::{AutoStart, GameState};
use dustfall::map::MapTile;
use dustfall::structures::{MatchStarted, StructureKind};
use dustfall::units::UnitKind;

const RESTARTS: u32 = 3;
const SECONDS_PER_MATCH: f32 = 4.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(GamePlugins)
        .insert_resource(AutoStart(true))
        .add_systems(Update, restart.run_if(resource_exists::<MatchStarted>))
        .run();
}

fn restart(
    time: Res<Time<Real>>,
    mut since: Local<f32>,
    mut restarts: Local<u32>,
    entities: Query<Entity>,
    units: Query<(), With<UnitKind>>,
    structures: Query<(), With<StructureKind>>,
    tiles: Query<(), With<MapTile>>,
    mut next: ResMut<NextState<GameState>>,
    mut exit: MessageWriter<AppExit>,
) {
    *since += time.delta_secs();
    if *since < SECONDS_PER_MATCH {
        return;
    }
    *since = 0.0;
    info!(
        "match {}: {} entities, {} units, {} structures, {} map tiles",
        *restarts + 1,
        entities.iter().count(),
        units.iter().count(),
        structures.iter().count(),
        tiles.iter().count()
    );
    if *restarts == RESTARTS {
        exit.write(AppExit::Success);
        return;
    }
    *restarts += 1;
    next.set(GameState::Match);
}
