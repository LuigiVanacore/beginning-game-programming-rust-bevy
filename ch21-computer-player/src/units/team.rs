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

    /// The row of unit sprites drawn in this team's color.
    pub fn color(self) -> TeamColor {
        match self {
            Team::Blue => TeamColor::Blue,
            Team::Red => TeamColor::Red,
        }
    }

    /// The team color, for things drawn in code.
    pub fn display_color(self) -> Color {
        match self {
            Team::Blue => Color::srgb(0.2, 0.55, 1.0),
            Team::Red => Color::srgb(1.0, 0.3, 0.25),
        }
    }

    /// 0 for the first team, 1 for the second: the index of the team's start
    /// position in the map file, and of its entries in per-team arrays.
    pub fn index(self) -> usize {
        match self {
            Team::Blue => 0,
            Team::Red => 1,
        }
    }
}
