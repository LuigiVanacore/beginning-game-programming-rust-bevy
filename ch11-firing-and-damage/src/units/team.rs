//! The two sides of a match.

use bevy::prelude::*;

use crate::atlas::TeamColor;

/// The two sides of a match.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Team {
    Blue,
    Red,
}

/// The team the person at the keyboard controls. The other one belongs to the
/// computer.
pub const PLAYER_TEAM: Team = Team::Blue;

impl Team {
    /// Both teams.
    pub const ALL: [Team; 2] = [Team::Blue, Team::Red];

    pub fn color(self) -> TeamColor {
        match self {
            Team::Blue => TeamColor::Blue,
            Team::Red => TeamColor::Red,
        }
    }

    /// Index of this team's start position in the map file.
    pub fn start_index(self) -> usize {
        match self {
            Team::Blue => 0,
            Team::Red => 1,
        }
    }
}
