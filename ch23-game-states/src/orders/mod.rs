//! Orders: what each unit has been told to do, and the player's commands
//! that give them.
//!
//! | Input                        | Order                                 |
//! |------------------------------|---------------------------------------|
//! | Right click on the ground    | move, ignoring enemies                |
//! | Right click on an enemy      | attack that enemy                     |
//! | Right click on crystals      | workers harvest, the others move      |
//! | A, then left click           | attack-move: walk, fight what you meet |
//! | S                            | stop                                  |
//!
//! Commands that need no position on the map (stop, train a unit...) are
//! [`PlayerCommand`] messages, sent by the keyboard and by the command card.
//! The card is a 3×3 grid of slots, each with a fixed key (Q W E / A S D /
//! Z X C): what a slot does depends on the selection and on the card's page,
//! and is kept in the [`CommandCard`] resource, which the interface fills.
//!
//! The AI gives the same orders, by inserting the same [`Order`]
//! components: there is no separate rule set for the computer.

mod card;
mod clicks;
mod group;
mod markers;

use bevy::prelude::*;

use crate::camera::CameraSystems;
use crate::game_state::{GameState, MatchState};
use crate::map::Grid;

pub use card::{CARD_KEYS, CARD_SLOTS, CardAction, CardPage, CommandCard};
pub use group::send_group;

/// What a unit is doing, as far as its commander is concerned.
#[derive(Component, Clone, Copy, Debug, PartialEq, Default)]
pub enum Order {
    /// Standing still. Armed units fire at enemies that come close.
    #[default]
    Idle,
    /// Walking to a point, ignoring enemies: the way to retreat.
    Move,
    /// Walking to a point and fighting every enemy met on the way.
    AttackMove { destination: Vec2 },
    /// Chasing and attacking one enemy until it dies.
    Attack(Entity),
    /// Carrying crystals from a deposit to a command center, over and over.
    Harvest(Entity),
    /// Building a structure: walking to the site and working on it.
    Build(Entity),
}

/// Whether the next left click selects units or gives an attack-move order.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CommandMode {
    #[default]
    Normal,
    /// The player pressed A: the next left click picks the destination.
    AttackMove,
    /// The player chose a structure to build: the next left click places it.
    Place(crate::structures::StructureKind),
}

/// The systems that turn input into orders. Selection runs after them, so a
/// click used for an order doesn't also change the selection.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct OrderSystems;

/// A command of the player that doesn't need a position on the map. The
/// keyboard and the buttons of the command card both send these messages,
/// so every command has one implementation, whatever triggered it.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerCommand {
    /// Train the unit at this index of `produces`, in the selected
    /// structures.
    Train(usize),
    /// Place the structure at this index of `builds`, with the selected
    /// workers.
    Build(usize),
    /// Remove the last unit from a queue, with a refund.
    CancelTraining,
    /// Remove one queued unit from one structure, with a refund: a click on
    /// the queue in the selection panel.
    CancelQueued {
        structure: Entity,
        index: usize,
    },
    Stop,
    /// The next left click gives an attack-move order.
    AttackMove,
    /// Show the page of the structures the selected workers can build.
    OpenBuildPage,
    /// Back to the main page of the card.
    Back,
}

/// A short message for the player: why a command was refused, or that
/// something happened that needs their attention.
#[derive(Message, Clone, Debug)]
pub struct Notice(pub String);

/// The player's orders and commands.
pub struct OrdersPlugin;

impl Plugin for OrdersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CommandMode>()
            .init_resource::<CommandCard>()
            .add_message::<PlayerCommand>()
            .add_message::<Notice>()
            // Orders only while the match runs: not in the menu, not paused.
            .configure_sets(
                Update,
                OrderSystems
                    .after(CameraSystems)
                    .run_if(in_state(MatchState::Running)),
            )
            .add_systems(
                OnExit(GameState::Match),
                |mut mode: ResMut<CommandMode>,
                 mut card: ResMut<CommandCard>| {
                    *mode = CommandMode::Normal;
                    *card = CommandCard::default();
                },
            )
            .add_systems(
                Update,
                (
                    card::read_command_keys,
                    card::turn_card_page,
                    clicks::choose_command_mode,
                    clicks::give_orders,
                    clicks::stop_units,
                )
                    .chain()
                    .in_set(OrderSystems)
                    .run_if(resource_exists::<Grid>),
            )
            .add_systems(
                Update,
                (
                    markers::draw_order_markers,
                    markers::draw_attack_move_cursor,
                ),
            );
    }
}
