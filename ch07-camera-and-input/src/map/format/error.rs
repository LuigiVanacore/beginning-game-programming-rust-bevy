//! What can be wrong in a map file.

use std::fmt;

/// Everything that can be wrong in a map file. Line and column numbers start
/// from 1, like in a text editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapError {
    Empty,
    RowLength {
        line: usize,
        expected: usize,
        found: usize,
    },
    UnknownSymbol {
        line: usize,
        column: usize,
        symbol: char,
    },
    DuplicateStart {
        line: usize,
        player: usize,
    },
    MissingStart {
        player: usize,
    },
}

impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MapError::Empty => write!(f, "the map has no rows"),
            MapError::RowLength {
                line,
                expected,
                found,
            } => write!(
                f,
                "line {line}: {found} cells, but the first row has {expected}"
            ),
            MapError::UnknownSymbol {
                line,
                column,
                symbol,
            } => write!(
                f,
                "line {line}, column {column}: unknown symbol '{symbol}'"
            ),
            MapError::DuplicateStart { line, player } => {
                write!(
                    f,
                    "line {line}: player {player} has a second start position"
                )
            }
            MapError::MissingStart { player } => {
                write!(f, "player {player} has no start position")
            }
        }
    }
}

impl std::error::Error for MapError {}
