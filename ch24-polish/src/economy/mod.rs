//! The economy: crystals, the workers that harvest them, and the supply
//! limit.
//!
//! Harvesting is a small state machine. A worker ordered to harvest walks to
//! a deposit, gathers a load, carries it to the nearest command center, and
//! starts over:
//!
//! ```text
//!            arrived                   full
//! ToDeposit ─────────> Gathering ─────────────> ToDropOff
//!     ^                                              │
//!     └──────────────── unloaded ────────────────────┘
//! ```

mod bank;
mod harvest;

use bevy::prelude::*;

use crate::TILE_SIZE;
use crate::game_state::GameState;
use crate::map::{Grid, MapProp, Prop};
use crate::movement::MovementSystems;
use crate::orders::OrderSystems;
use crate::stats::Stats;
use crate::structures::MatchStarted;
pub use bank::{Supply, Treasury};

/// The radius of a deposit, for distances. Deposits fill most of a cell.
pub const DEPOSIT_RADIUS: f32 = 28.0;

/// A harvester whose deposit runs out looks for another one this close to it.
const SEARCH_RADIUS: f32 = TILE_SIZE * 8.0;

/// A crystal deposit: one cell of crystals on the map.
#[derive(Component, Debug)]
pub struct Deposit {
    pub crystals: u32,
    /// How much a worker takes in one trip.
    pub cargo: u32,
}

/// A unit that can harvest: workers.
#[derive(Component, Debug, Default)]
pub struct Harvester {
    pub step: HarvestStep,
    pub carrying: u32,
    /// Where the last deposit was, to find another one nearby when it runs
    /// out.
    pub last_deposit: Option<Vec2>,
}

/// Where a worker is in its harvesting trip.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum HarvestStep {
    #[default]
    ToDeposit,
    Gathering {
        elapsed: f32,
    },
    ToDropOff,
}

/// Crystals, supply and harvesting.
pub struct EconomyPlugin;

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Supply>()
            .add_systems(
                OnExit(GameState::Match),
                |mut commands: Commands, mut supply: ResMut<Supply>| {
                    commands.remove_resource::<Treasury>();
                    *supply = Supply::default();
                },
            )
            .add_observer(free_deposit_cell)
            .add_systems(
                Update,
                (
                    make_deposits.run_if(resource_exists::<Stats>),
                    (bank::update_supply, harvest::harvest)
                        .chain()
                        .after(OrderSystems)
                        .before(MovementSystems)
                        .run_if(resource_exists::<MatchStarted>),
                ),
            );
    }
}

/// Crystal props on the map become deposits once the stats are loaded.
fn make_deposits(
    mut commands: Commands,
    stats: Res<Stats>,
    props: Query<(Entity, &MapProp), Without<Deposit>>,
) {
    let economy = &stats.economy;
    for (entity, prop) in &props {
        let deposit = match prop.kind {
            Prop::Crystals => Deposit {
                crystals: economy.deposit_crystals,
                cargo: economy.cargo,
            },
            Prop::RichCrystals => Deposit {
                crystals: economy.rich_deposit_crystals,
                cargo: economy.rich_cargo,
            },
            _ => continue,
        };
        commands.entity(entity).insert(deposit);
    }
}

/// Observer: a deposit that runs out leaves its cell free to walk on.
fn free_deposit_cell(
    remove: On<Remove<Deposit>>,
    props: Query<&MapProp>,
    grid: Option<ResMut<Grid>>,
) {
    if let (Ok(prop), Some(mut grid)) = (props.get(remove.entity), grid) {
        grid.set_blocked(prop.cell, false);
    }
}
