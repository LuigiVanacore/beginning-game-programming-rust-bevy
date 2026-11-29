//! Team colors for structures, with a shader.
//!
//! The structures of the art pack are gray with orange details, the same for
//! every team. A small fragment shader (`assets/shaders/team_color.wgsl`)
//! finds the orange pixels and paints them in the team's color, keeping
//! their light and shade. Every structure is drawn by a rectangle mesh with
//! a [`TeamColorMaterial`] instead of a sprite.
//!
//! The swap happens in an observer: structures are spawned with a sprite like
//! everything else, and the observer replaces it. The rest of the game never
//! knows.

use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

use crate::atlas::cell_uv_rect;
use crate::structures::{StructureKind, UnderConstruction};
use crate::units::Team;

const SHADER_PATH: &str = "shaders/team_color.wgsl";
/// Construction sites are drawn see-through.
const SITE_ALPHA: f32 = 0.5;

/// The material that draws structures with their team's color.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct TeamColorMaterial {
    #[uniform(0)]
    pub params: TeamColorParams,
    #[texture(1)]
    #[sampler(2)]
    pub texture: Handle<Image>,
}

/// The material's numbers, laid out for the GPU by `ShaderType`.
#[derive(ShaderType, Clone, Copy, Debug)]
pub struct TeamColorParams {
    /// The color that replaces the orange details.
    pub team_color: LinearRgba,
    /// The cell of the sprite sheet to draw: min x, min y, max x, max y.
    pub uv_rect: Vec4,
    /// Multiplies the final color: its alpha fades construction sites.
    pub tint: LinearRgba,
}

impl Material2d for TeamColorMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_PATH.into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Team colors for structures.
pub struct TeamColorPlugin;

impl Plugin for TeamColorPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<TeamColorMaterial>::default())
            .add_observer(use_team_color)
            .add_systems(Update, fade_construction_sites);
    }
}

/// Observer: replaces the sprite of every new structure with a rectangle
/// drawn by the team color shader.
fn use_team_color(
    add: On<Add<StructureKind>>,
    mut commands: Commands,
    structures: Query<(&Sprite, &Team)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<TeamColorMaterial>>,
    mut shared_meshes: Local<Vec<(Vec2, Handle<Mesh>)>>,
) {
    let Ok((sprite, team)) = structures.get(add.entity) else {
        return;
    };
    let (Some(atlas), Some(size)) = (&sprite.texture_atlas, sprite.custom_size)
    else {
        return;
    };
    let uv = cell_uv_rect(atlas.index);
    let material = materials.add(TeamColorMaterial {
        params: TeamColorParams {
            team_color: team.display_color().into(),
            uv_rect: Vec4::new(uv.min.x, uv.min.y, uv.max.x, uv.max.y),
            tint: LinearRgba::WHITE,
        },
        texture: sprite.image.clone(),
    });
    // One rectangle per size, shared by every structure of that size.
    let mesh = match shared_meshes.iter().find(|(shared, _)| *shared == size) {
        Some((_, mesh)) => mesh.clone(),
        None => {
            let mesh = meshes.add(Rectangle::from_size(size));
            shared_meshes.push((size, mesh.clone()));
            mesh
        }
    };
    commands
        .entity(add.entity)
        .remove::<Sprite>()
        .insert((Mesh2d(mesh), MeshMaterial2d(material)));
}

/// Sites under construction are translucent; finished ones solid.
fn fade_construction_sites(
    structures: Query<(
        &MeshMaterial2d<TeamColorMaterial>,
        Has<UnderConstruction>,
    )>,
    mut materials: ResMut<Assets<TeamColorMaterial>>,
) {
    for (handle, building) in &structures {
        let alpha = if building { SITE_ALPHA } else { 1.0 };
        // Look before writing: a write marks the asset as changed and
        // uploads it to the GPU again.
        if let Some(mut material) = materials.get_mut(&handle.0)
            && material.params.tint.alpha != alpha
        {
            material.params.tint = LinearRgba::WHITE.with_alpha(alpha);
        }
    }
}
