//! Dustfall: a small 2D real-time strategy game built with Bevy.
//!
//! The game lives in a library crate so that both the game binary
//! (`src/main.rs`) and the small programs in `examples/` can share the same
//! plugins and types.

pub mod ai;
pub mod atlas;
pub mod camera;
pub mod combat;
pub mod construction;
pub mod economy;
pub mod effects;
pub mod fog;
pub mod game_state;
pub mod map;
pub mod movement;
pub mod orders;
pub mod selection;
pub mod spatial;
pub mod stats;
pub mod structures;
pub mod team_color;
pub mod ui;
pub mod units;

use bevy::prelude::*;

/// Every plugin of the game, in one group, so the game and the examples
/// build the same app.
pub struct GamePlugins;

impl PluginGroup for GamePlugins {
    fn build(self) -> bevy::app::PluginGroupBuilder {
        bevy::app::PluginGroupBuilder::start::<Self>()
            .add(game_state::GameStatePlugin)
            .add(atlas::AtlasPlugin)
            .add(map::MapPlugin)
            .add(stats::StatsPlugin)
            .add(camera::CameraPlugin)
            .add(structures::StructuresPlugin)
            .add(construction::ConstructionPlugin)
            .add(economy::EconomyPlugin)
            .add(selection::SelectionPlugin)
            .add(orders::OrdersPlugin)
            .add(movement::MovementPlugin)
            .add(combat::CombatPlugin)
            .add(ui::UiPlugin)
            .add(ai::AiPlugin)
            .add(effects::EffectsPlugin)
            .add(fog::FogPlugin)
            .add(team_color::TeamColorPlugin)
    }
}

/// Size of one map tile in world units.
///
/// Every distance in the game is measured in world units, and the camera
/// shows one world unit as one screen pixel when it is not zoomed. The
/// textures are twice as detailed (128 pixels per tile), so they stay sharp
/// when the player zooms in.
pub const TILE_SIZE: f32 = 64.0;
