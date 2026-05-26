//! Which sprite draws each cell and each prop.

use bevy::prelude::*;

use super::{Grid, Prop, Terrain, autotile};
use crate::atlas::{PropSprite, TerrainSprite};

/// Chooses the atlas index that draws the terrain of `cell`.
pub(super) fn terrain_sprite(grid: &Grid, cell: UVec2) -> usize {
    use TerrainSprite::*;
    match grid.terrain(cell) {
        Terrain::Ground => pick(cell, &[Ground, GroundAlt]).index(),
        Terrain::Forest => {
            pick(cell, &[GroundTrees, GroundForest, GroundDenseForest]).index()
        }
        Terrain::MushroomForest => pick(
            cell,
            &[
                GroundMushrooms,
                GroundMushroomGrove,
                GroundDenseMushroomGrove,
            ],
        )
        .index(),
        Terrain::Ice => pick(cell, &[Ice, IceAlt]).index(),
        Terrain::Canal => {
            // Out of the map counts as liquid: a canal reaching the edge
            // looks like it keeps flowing beyond it.
            let mask = autotile::neighbor_mask(cell, |position| {
                match grid.cell(position) {
                    Some(neighbor) => grid.terrain(neighbor).is_liquid(),
                    None => true,
                }
            });
            autotile::canal_piece(mask).unwrap_or(Ice.index())
        }
    }
}

/// Chooses the atlas index of a prop.
pub(super) fn prop_sprite(kind: Prop, cell: UVec2) -> usize {
    use PropSprite::*;
    match kind {
        Prop::RedRock => pick(cell, &[RedRock, RedRocks, RedBoulders]).index(),
        Prop::BlueRock => {
            pick(cell, &[BlueRock, BlueRocks, BlueBoulders]).index()
        }
        Prop::Cactus => pick(cell, &[Cactus, CactusCluster]).index(),
        Prop::Crystals => RedCrystals.index(),
        Prop::RichCrystals => BlueCrystalsRich.index(),
    }
}

/// Picks one of several variants for a cell. The choice looks random, but it
/// depends only on the cell, so the map looks the same every time.
fn pick<T: Copy>(cell: UVec2, variants: &[T]) -> T {
    // Multiply each coordinate by a large odd number and mix the results:
    // neighboring cells end up with unrelated values.
    let hash =
        cell.x.wrapping_mul(73_856_093) ^ cell.y.wrapping_mul(19_349_663);
    variants[(hash >> 4) as usize % variants.len()]
}
