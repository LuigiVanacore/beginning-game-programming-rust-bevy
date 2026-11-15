//! The starting bases: the structures and units each team begins with.

use bevy::prelude::*;

use super::kind::FOOTPRINT_SIZE;
use super::placement::{exit_cell, find_site, spawn_structure};
use super::{Footprint, MatchStarted, StructureKind};
use crate::atlas::SpriteAtlas;
use crate::economy::Treasury;
use crate::map::{Grid, MapData, MovementLayer};
use crate::stats::Stats;
use crate::units::{Team, UnitKind, spawn_unit};

/// The starting base, as offsets of each structure's anchor from the start
/// position of the blue team. The red team's base is the same layout rotated
/// by 180 degrees, like the map.
const BASE_LAYOUT: [(StructureKind, IVec2); 4] = [
    (StructureKind::CommandCenter, IVec2::new(-1, -1)),
    (StructureKind::Barracks, IVec2::new(3, 1)),
    (StructureKind::Factory, IVec2::new(3, -3)),
    (StructureKind::Generator, IVec2::new(-4, 1)),
];

/// The units each team starts with, around its command center.
const STARTING_UNITS: [(UnitKind, usize); 2] =
    [(UnitKind::Worker, 4), (UnitKind::Trooper, 2)];

/// Where a structure goes in a team's base: the blue offset as is, or
/// rotated for red. Rotating a footprint moves its anchor from the
/// south-west corner to the north-east one, hence the `size - 1`.
fn layout_anchor(start: UVec2, offset: IVec2, team: Team) -> IVec2 {
    match team {
        Team::Blue => start.as_ivec2() + offset,
        Team::Red => {
            start.as_ivec2() - offset - (FOOTPRINT_SIZE.as_ivec2() - 1)
        }
    }
}

/// Spawns both bases on the map's start positions, and starts the match.
pub(super) fn spawn_bases(
    mut commands: Commands,
    map: Res<MapData>,
    mut grid: ResMut<Grid>,
    stats: Res<Stats>,
    atlas: Res<SpriteAtlas>,
) {
    for team in Team::ALL {
        let start = map.starts[team.index()];
        let mut spawner = BaseSpawner {
            commands: &mut commands,
            grid: &mut grid,
            stats: &stats,
            atlas: &atlas,
            team,
        };
        let command_center = spawner.structures(start);
        let around = command_center.map_or(start, |footprint| {
            let middle = spawner.grid.world_size() / 2.0;
            exit_cell(spawner.grid, footprint, middle).unwrap_or(start)
        });
        spawner.units(around);
    }
    commands.insert_resource(Treasury::new(stats.economy.starting_crystals));
    commands.insert_resource(MatchStarted);
}

/// What spawning one team's base needs.
struct BaseSpawner<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    grid: &'a mut Grid,
    stats: &'a Stats,
    atlas: &'a SpriteAtlas,
    team: Team,
}

impl BaseSpawner<'_, '_, '_> {
    /// Spawns the structures of `BASE_LAYOUT` around `start`, and returns
    /// the footprint of the command center.
    fn structures(&mut self, start: UVec2) -> Option<Footprint> {
        let mut command_center = None;
        for (kind, offset) in BASE_LAYOUT {
            let wanted = layout_anchor(start, offset, self.team)
                .max(IVec2::ZERO)
                .as_uvec2();
            let Some(anchor) = find_site(self.grid, wanted, kind.size()) else {
                warn!("no room for {kind:?} of team {:?}", self.team);
                continue;
            };
            spawn_structure(
                self.commands,
                self.grid,
                self.stats,
                self.atlas,
                kind,
                self.team,
                anchor,
            );
            if kind == StructureKind::CommandCenter {
                command_center = Some(Footprint::of(kind, anchor));
            }
        }
        command_center
    }

    /// Spawns the `STARTING_UNITS` on the free cells around `around`.
    fn units(&mut self, around: UVec2) {
        let count = STARTING_UNITS.iter().map(|(_, count)| count).sum();
        let cells =
            self.grid.cells_around(around, MovementLayer::Ground, count);
        let kinds = STARTING_UNITS
            .iter()
            .flat_map(|&(kind, count)| std::iter::repeat_n(kind, count));
        for (kind, cell) in kinds.zip(cells) {
            spawn_unit(
                self.commands,
                self.stats,
                self.atlas,
                kind,
                self.team,
                self.grid.cell_center(cell),
            );
        }
    }
}
