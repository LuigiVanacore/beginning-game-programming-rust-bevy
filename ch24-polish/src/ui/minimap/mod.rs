//! The minimap: the whole map in a small image, redrawn a few times per
//! second, with the units, the structures, the crystals and the part of the
//! map the camera shows. Clicking it moves the camera.
//!
//! The image is an `Image` asset that we fill pixel by pixel, like a tiny
//! software renderer ([`canvas`]): three pixels per map cell.

mod canvas;

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat,
};
use bevy::ui::RelativeCursorPosition;

use crate::camera::{
    self, BOTTOM_PANEL_HEIGHT, CameraSystems, RtsCamera, TOP_BAR_HEIGHT,
    center_view_on,
};
use crate::economy::Deposit;
use crate::fog::Fog;
use crate::game_state::GameState;
use crate::map::{Grid, MapProp};
use crate::structures::Footprint;
use crate::units::{Locomotion, Team};
use canvas::{Canvas, Knowledge};

/// Pixels per map cell.
const CELL_PIXELS: u32 = 3;
/// The size of the minimap on screen: the height of its block, less a
/// border. The minimap is square, centered in the block.
const SIZE: f32 =
    super::theme::BLOCK_HEIGHT - 2.0 * (super::theme::BLOCK_PADDING + 1.0);
const REDRAW_SECONDS: f32 = 0.2;

/// The minimap's image, drawing and clicks.
pub fn plugin(app: &mut App) {
    app.add_systems(OnExit(GameState::Match), |mut commands: Commands| {
        commands.remove_resource::<MinimapImage>();
    })
    .add_systems(
        Update,
        (create_minimap_image, draw_minimap).run_if(in_state(GameState::Match)),
    )
    // A click on the minimap moves the camera before it is clamped to the
    // map.
    .add_systems(
        Update,
        click_minimap
            .before(CameraSystems)
            .run_if(in_state(GameState::Match)),
    );
}

/// The node that shows the minimap.
#[derive(Component)]
pub struct Minimap;

/// The image the minimap is drawn into.
#[derive(Resource)]
pub struct MinimapImage(Handle<Image>);

/// The minimap node, for the bottom panel.
pub fn minimap_node() -> impl Bundle {
    (
        Minimap,
        Node {
            width: Val::Px(SIZE),
            height: Val::Px(SIZE),
            ..default()
        },
        // Empty until the map is drawn and the image exists.
        ImageNode::default(),
        RelativeCursorPosition::default(),
    )
}

/// Creates the image once the map size is known.
fn create_minimap_image(
    mut commands: Commands,
    grid: Option<Res<Grid>>,
    existing: Option<Res<MinimapImage>>,
    mut images: ResMut<Assets<Image>>,
    mut node: Single<&mut ImageNode, With<Minimap>>,
) {
    let (Some(grid), None) = (grid, existing) else {
        return;
    };
    let size = grid.size() * CELL_PIXELS;
    let mut image = Image::new_fill(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        // The CPU keeps the pixels, since we rewrite them all the time.
        RenderAssetUsages::default(),
    );
    // Crisp pixels instead of a blur when the image is scaled up.
    image.sampler = ImageSampler::nearest();
    let handle = images.add(image);
    node.image = handle.clone();
    commands.insert_resource(MinimapImage(handle));
}

/// Redraws the minimap image a few times per second.
fn draw_minimap(
    time: Res<Time>,
    mut since_redraw: Local<f32>,
    minimap: Option<Res<MinimapImage>>,
    mut images: ResMut<Assets<Image>>,
    grid: Option<Res<Grid>>,
    window: Single<&Window>,
    camera: Single<(&Transform, &Projection), With<RtsCamera>>,
    units: Query<(&Transform, &Team), With<Locomotion>>,
    structures: Query<(&Footprint, &Team)>,
    deposits: Query<&MapProp, With<Deposit>>,
    fog: Option<Res<Fog>>,
) {
    let (Some(minimap), Some(grid)) = (minimap, grid) else {
        return;
    };
    *since_redraw += time.delta_secs();
    if *since_redraw < REDRAW_SECONDS {
        return;
    }
    *since_redraw = 0.0;
    let Some(mut image) = images.get_mut(&minimap.0) else {
        return;
    };
    // The canvas borrows the image's own pixels, and hands them back at the
    // end: no new buffer on every redraw.
    let Some(pixels) = image.data.take() else {
        return;
    };
    let mut canvas = Canvas {
        pixels,
        size: grid.size() * CELL_PIXELS,
    };
    let knowledge = Knowledge {
        grid: &grid,
        fog: fog.as_deref(),
    };
    canvas.terrain(&knowledge);
    canvas.deposits(&knowledge, deposits.iter().map(|prop| prop.cell));
    canvas.structures(&knowledge, structures.iter());
    let positions = units
        .iter()
        .map(|(transform, team)| (transform.translation.truncate(), *team));
    canvas.units(&knowledge, positions);
    let (transform, projection) = *camera;
    canvas.outline(visible_area(transform, projection, window.size()));
    image.data = Some(canvas.pixels);
}

/// The part of the world the camera shows, between the two bars.
fn visible_area(
    transform: &Transform,
    projection: &Projection,
    window: Vec2,
) -> Rect {
    let scale = camera::scale(projection);
    let center = transform.translation.truncate();
    let half = window * scale / 2.0;
    Rect {
        min: Vec2::new(
            center.x - half.x,
            center.y - half.y + BOTTOM_PANEL_HEIGHT * scale,
        ),
        max: Vec2::new(
            center.x + half.x,
            center.y + half.y - TOP_BAR_HEIGHT * scale,
        ),
    }
}

/// Pressing or dragging on the minimap centers the camera on that point.
fn click_minimap(
    buttons: Res<ButtonInput<MouseButton>>,
    grid: Option<Res<Grid>>,
    minimap: Single<&RelativeCursorPosition, With<Minimap>>,
    camera: Single<(&mut Transform, &Projection), With<RtsCamera>>,
    mut dragging: Local<bool>,
) {
    let Some(grid) = grid else {
        return;
    };
    // Only a press that starts on the minimap moves the camera: a selection
    // box dragged over it from the world must not.
    if buttons.just_pressed(MouseButton::Left) {
        *dragging = minimap.cursor_over();
    }
    if !buttons.pressed(MouseButton::Left) {
        *dragging = false;
    }
    if !*dragging || !minimap.cursor_over() {
        return;
    }
    let Some(normalized) = minimap.normalized else {
        return;
    };
    // `normalized` goes from -0.5 to 0.5 with `y` pointing down; the world's
    // `y` points up.
    let fraction = Vec2::new(normalized.x + 0.5, 0.5 - normalized.y);
    let target = fraction * grid.world_size();
    let (mut transform, projection) = camera.into_inner();
    center_view_on(&mut transform, projection, target);
}
