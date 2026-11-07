//! The computer against itself: both teams are played by the AI, at three
//! times the normal speed. A log line every few seconds tells how each side
//! is doing.
//!
//! cargo run --example skirmish

use bevy::prelude::*;
use dustfall::GamePlugins;
use dustfall::ai::{AiPlayer, AiTeams};
use dustfall::economy::{Harvester, Treasury};
use dustfall::game_state::AutoStart;
use dustfall::structures::{MatchStarted, StructureKind};
use dustfall::units::{Team, UnitKind, Weapon};

const SPEED: f64 = 3.0;
/// How often, in game seconds, the state of each AI is logged.
const REPORT_SECONDS: f32 = 15.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Dustfall: skirmish".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(GamePlugins)
        // Straight into a match, no menu.
        .insert_resource(AutoStart(true))
        .insert_resource(AiTeams(vec![Team::Blue, Team::Red]))
        .add_systems(Startup, speed_up)
        .add_systems(Update, report.run_if(resource_exists::<MatchStarted>))
        .run();
}

fn speed_up(mut time: ResMut<Time<Virtual>>) {
    time.set_relative_speed_f64(SPEED);
}

fn report(
    time: Res<Time>,
    mut since: Local<f32>,
    treasury: Res<Treasury>,
    ais: Query<&AiPlayer>,
    workers: Query<&Team, With<Harvester>>,
    army: Query<(&Team, &UnitKind), With<Weapon>>,
    structures: Query<(&Team, &StructureKind)>,
) {
    *since += time.delta_secs();
    if *since < REPORT_SECONDS {
        return;
    }
    *since = 0.0;
    for ai in &ais {
        let team = ai.team;
        let workers = workers.iter().filter(|owner| **owner == team).count();
        let army = army.iter().filter(|(owner, _)| **owner == team).count();
        let mut buildings: Vec<String> = structures
            .iter()
            .filter(|(owner, _)| **owner == team)
            .map(|(_, kind)| format!("{kind:?}"))
            .collect();
        buildings.sort();
        info!(
            "t={:.0}s {team:?}: crystals {}, workers {workers}, \
             army {army}, {:?} (next wave {}), {}",
            time.elapsed_secs(),
            treasury.crystals(team),
            ai.state,
            ai.wave_threshold,
            buildings.join(" ")
        );
    }
}
