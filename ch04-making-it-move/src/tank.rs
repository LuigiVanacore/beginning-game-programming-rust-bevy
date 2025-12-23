//! The tank: the one entity that the player drives.

use bevy::prelude::*;

use crate::ground::GROUND_Z;

/// The tank's picture, relative to the `assets` folder.
const TANK_PATH: &str = "PNG/Default size/Unit/scifiUnit_09.png";

/// The tank is drawn above the ground.
const TANK_Z: f32 = GROUND_Z + 1.0;

/// A component is plain data attached to an entity. This one says how fast
/// the entity drives, in world units per second.
#[derive(Component)]
pub struct Speed(f32);

impl Speed {
    /// How far to move in `direction` during a frame that lasted `seconds`.
    /// Multiplying by the frame time makes the speed independent of the
    /// frame rate.
    fn step(&self, direction: Vec2, seconds: f32) -> Vec3 {
        (direction * self.0 * seconds).extend(0.0)
    }
}

/// Spawns an entity with three components: what it looks like (`Sprite`),
/// where it is (`Transform`), and how fast it drives (`Speed`).
pub fn spawn_tank(mut commands: Commands, asset_server: Res<AssetServer>) {
    let image: Handle<Image> = asset_server.load(TANK_PATH);
    commands.spawn((
        Sprite::from_image(image),
        Transform::from_xyz(0.0, 0.0, TANK_Z),
        Speed(200.0),
    ));
}

/// Moves every entity that has a `Speed`, following the arrow keys.
///
/// The parameters tell Bevy what the system needs: the keyboard state, the
/// clock, and a query over all entities with `Speed`, `Transform` and
/// `Sprite`. Bevy finds them and passes them in.
pub fn drive_tank(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut tanks: Query<(&Speed, &mut Transform, &mut Sprite)>,
) {
    let direction = arrow_direction(&keys);
    for (speed, mut transform, mut sprite) in &mut tanks {
        transform.translation += speed.step(direction, time.delta_secs());
        // The sprite faces right; mirror it when driving left.
        if direction.x != 0.0 {
            sprite.flip_x = direction.x < 0.0;
        }
    }
}

/// The direction of the arrow keys held down: a vector of length 1, or
/// zero when no arrow key is held.
fn arrow_direction(keys: &ButtonInput<KeyCode>) -> Vec2 {
    let mut direction = Vec2::ZERO;
    if keys.pressed(KeyCode::ArrowLeft) {
        direction.x -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) {
        direction.x += 1.0;
    }
    if keys.pressed(KeyCode::ArrowDown) {
        direction.y -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowUp) {
        direction.y += 1.0;
    }
    // Without normalizing, diagonal moves would be faster.
    direction.normalize_or_zero()
}
