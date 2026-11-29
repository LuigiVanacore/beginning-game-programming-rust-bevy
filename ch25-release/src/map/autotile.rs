//! Autotiling: choosing the right canal piece for a cell by looking at its
//! neighbors.
//!
//! The map file marks every canal cell with the same symbol, `~`. When we
//! draw a canal cell, we look at its four neighbors and build a 4-bit mask:
//! one bit for every side where the canal continues. The 16 possible masks
//! map to the canal pieces of the sprite sheet (a straight piece, a curve, a
//! junction...). Only the mask 0, a canal cell with no liquid around it, has
//! no piece: we draw it as a small ice pond.

use bevy::math::{IVec2, UVec2};

/// Bit set when the canal continues to the north (towards +y).
pub const NORTH: u8 = 0b0001;
/// Bit set when the canal continues to the east (towards +x).
pub const EAST: u8 = 0b0010;
/// Bit set when the canal continues to the south (towards -y).
pub const SOUTH: u8 = 0b0100;
/// Bit set when the canal continues to the west (towards -x).
pub const WEST: u8 = 0b1000;

/// The four directions with their bit, in the order of the bits.
const DIRECTIONS: [(IVec2, u8); 4] = [
    (IVec2::new(0, 1), NORTH),
    (IVec2::new(1, 0), EAST),
    (IVec2::new(0, -1), SOUTH),
    (IVec2::new(-1, 0), WEST),
];

/// Atlas index of the canal piece for every mask (the pieces drawn over
/// ground, in columns 4 to 8 of the sheet). Read a line as: "a canal that
/// continues to these sides uses this piece".
const CANAL_PIECES: [Option<usize>; 16] = [
    None,     // 0: isolated cell, no piece
    Some(43), // N: dead end, open to the north
    Some(42), // E: dead end, open to the east
    Some(40), // N + E: curve
    Some(44), // S: dead end, open to the south
    Some(4),  // N + S: straight, vertical
    Some(22), // E + S: curve
    Some(26), // N + E + S: junction
    Some(24), // W: dead end, open to the west
    Some(41), // N + W: curve
    Some(5),  // E + W: straight, horizontal
    Some(8),  // N + E + W: junction
    Some(23), // S + W: curve
    Some(25), // N + S + W: junction
    Some(7),  // E + S + W: junction
    Some(6),  // N + E + S + W: crossing
];

/// Computes the neighbor mask of `cell`. `is_liquid` tells whether the cell
/// at a given position is liquid. It receives positions outside the map
/// too, and decides what lies beyond the edge.
pub fn neighbor_mask(cell: UVec2, is_liquid: impl Fn(IVec2) -> bool) -> u8 {
    let cell = cell.as_ivec2();
    DIRECTIONS
        .iter()
        .filter(|(offset, _)| is_liquid(cell + *offset))
        .fold(0, |mask, (_, bit)| mask | bit)
}

/// The atlas index of the canal piece for `mask`, or `None` for an isolated
/// cell.
pub fn canal_piece(mask: u8) -> Option<usize> {
    CANAL_PIECES[mask as usize]
}
