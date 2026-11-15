//! The command card's model: a 3×3 grid of slots, each with a fixed key
//! (Q W E / A S D / Z X C). What a slot does depends on the selection and on
//! the card's page; the interface fills the slots, and the keys and buttons
//! read them.

use bevy::prelude::*;

use super::PlayerCommand;

/// The keys of the card's slots, row by row: the left hand's natural grid.
pub const CARD_KEYS: [KeyCode; CARD_SLOTS] = [
    KeyCode::KeyQ,
    KeyCode::KeyW,
    KeyCode::KeyE,
    KeyCode::KeyA,
    KeyCode::KeyS,
    KeyCode::KeyD,
    KeyCode::KeyZ,
    KeyCode::KeyX,
    KeyCode::KeyC,
];

/// Number of slots of the command card: three rows of three.
pub const CARD_SLOTS: usize = 9;

/// Which set of commands the card shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardPage {
    #[default]
    Main,
    /// The structures the selected workers can build.
    Build,
}

/// One slot of the command card.
#[derive(Clone, Debug, PartialEq)]
pub struct CardAction {
    pub command: PlayerCommand,
    /// The short name on the button.
    pub label: String,
    /// Crystals the command spends, shown on the button.
    pub cost: Option<u32>,
    /// The text shown when the cursor rests on the button.
    pub tooltip: String,
    /// False when the command would be refused now (crystals, requirements):
    /// the button is greyed out, but still sends the command, so that the
    /// player hears why.
    pub enabled: bool,
}

/// The commands the player can give now, slot by slot: filled by the
/// interface from the selection, read by the keys and the buttons.
#[derive(Resource, Default, PartialEq)]
pub struct CommandCard {
    pub page: CardPage,
    pub slots: [Option<CardAction>; CARD_SLOTS],
}

impl CommandCard {
    /// The key of a slot, for labels and tooltips: "Q" for the first.
    pub fn key_name(slot: usize) -> String {
        format!("{:?}", CARD_KEYS[slot])
            .trim_start_matches("Key")
            .to_string()
    }
}

/// Turns the keys of the card's slots into the [`PlayerCommand`] messages of
/// the slots.
pub(super) fn read_command_keys(
    keys: Res<ButtonInput<KeyCode>>,
    card: Res<CommandCard>,
    mut player_commands: MessageWriter<PlayerCommand>,
) {
    for (key, action) in CARD_KEYS.iter().zip(&card.slots) {
        if keys.just_pressed(*key)
            && let Some(action) = action
        {
            player_commands.write(action.command);
        }
    }
}

/// Opens and closes the build page. Choosing a structure, or Escape, goes
/// back to the main page.
pub(super) fn turn_card_page(
    keys: Res<ButtonInput<KeyCode>>,
    mut player_commands: MessageReader<PlayerCommand>,
    mut card: ResMut<CommandCard>,
) {
    let mut page = card.page;
    for command in player_commands.read() {
        match command {
            PlayerCommand::OpenBuildPage => page = CardPage::Build,
            PlayerCommand::Back | PlayerCommand::Build(_) => {
                page = CardPage::Main;
            }
            _ => {}
        }
    }
    if keys.just_pressed(KeyCode::Escape) {
        page = CardPage::Main;
    }
    if card.page != page {
        card.page = page;
    }
}
