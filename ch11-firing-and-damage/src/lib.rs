//! Dustfall: a small 2D real-time strategy game built with Bevy.
//!
//! The game lives in a library crate so that both the game binary
//! (`src/main.rs`) and the small programs in `examples/` can share the same
//! plugins and types.

pub mod atlas;
pub mod camera;
pub mod combat;
pub mod map;
pub mod movement;
pub mod orders;
pub mod selection;
pub mod units;

/// Size of one map tile in world units.
///
/// Every distance in the game is measured in world units, and the camera
/// shows one world unit as one screen pixel when it is not zoomed. The
/// textures are twice as detailed (128 pixels per tile), so they stay sharp
/// when the player zooms in.
pub const TILE_SIZE: f32 = 64.0;
