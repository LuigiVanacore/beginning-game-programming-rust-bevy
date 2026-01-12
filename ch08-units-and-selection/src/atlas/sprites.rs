//! The names of the sprites in the sheet: one enum per kind of sprite,
//! whose discriminants are their place in the sheet.

use super::{FIRST_UNIT_ROW, atlas_index};

/// The four color variants of the units.
///
/// The discriminant is how many rows the color is below the blue row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TeamColor {
    Blue = 0,
    Red = 1,
    Green = 2,
    Gray = 3,
}

impl TeamColor {
    /// All colors, in sheet order.
    pub const ALL: [TeamColor; 4] = [
        TeamColor::Blue,
        TeamColor::Red,
        TeamColor::Green,
        TeamColor::Gray,
    ];

    /// How many rows this color is below the blue row.
    pub const fn row_offset(self) -> u32 {
        self as u32
    }
}

/// Units. The discriminant is the column in the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnitSprite {
    Civilian = 6,
    Soldier = 7,
    Worker = 8,
    RocketSoldier = 9,
    HeavySoldier = 10,
    Sniper = 11,
    Van = 12,
    Truck = 13,
    Buggy = 14,
    Tank = 15,
    Hovertank = 16,
    Drill = 17,
}

impl UnitSprite {
    /// All unit sprites, in sheet order.
    pub const ALL: [UnitSprite; 12] = [
        UnitSprite::Civilian,
        UnitSprite::Soldier,
        UnitSprite::Worker,
        UnitSprite::RocketSoldier,
        UnitSprite::HeavySoldier,
        UnitSprite::Sniper,
        UnitSprite::Van,
        UnitSprite::Truck,
        UnitSprite::Buggy,
        UnitSprite::Tank,
        UnitSprite::Hovertank,
        UnitSprite::Drill,
    ];

    /// Atlas index of this unit, drawn in `color`.
    pub const fn index(self, color: TeamColor) -> usize {
        atlas_index(self as u32, FIRST_UNIT_ROW + color.row_offset())
    }
}

/// Structures. They exist in a single color (gray with orange details), so
/// the discriminant is directly the atlas index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StructureSprite {
    Radar = 14,
    RadarBase = 15,
    Turret = 16,
    DoubleTurret = 17,
    CommandCenter = 32,
    Hangar = 33,
    Barracks = 34,
    Bunker = 35,
    Warehouse = 50,
    Offices = 51,
    Dome = 52,
    Generator = 53,
    Antenna = 108,
    Lamp = 109,
    CrateBrown = 110,
    CrateGreen = 111,
}

impl StructureSprite {
    /// Atlas index of this sprite.
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// Things standing on the ground: plants, rocks and crystal deposits.
/// The discriminant is the atlas index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropSprite {
    ThinTree = 54,
    TallTree = 55,
    SmallMushroom = 56,
    BigMushroom = 57,
    Stump = 58,
    Shrub = 59,
    RedPebble = 72,
    RedRock = 73,
    RedRocks = 74,
    RedBoulders = 75,
    RedCrystals = 76,
    RedCrystalsRich = 77,
    BluePebble = 90,
    BlueRock = 91,
    BlueRocks = 92,
    BlueBoulders = 93,
    BlueCrystals = 94,
    BlueCrystalsRich = 95,
    Cactus = 112,
    CactusCluster = 113,
}

impl PropSprite {
    /// Atlas index of this sprite.
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// Full ground tiles. The canal pieces get their own type in the map
/// chapter, where we pick them automatically.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TerrainSprite {
    Ground = 0,
    GroundAlt = 1,
    GroundTree = 2,
    GroundTrees = 3,
    Ice = 18,
    IceAlt = 19,
    GroundForest = 20,
    GroundDenseForest = 21,
    GroundMushroom = 36,
    GroundMushrooms = 37,
    GroundMushroomGrove = 38,
    GroundDenseMushroomGrove = 39,
}

impl TerrainSprite {
    /// Atlas index of this sprite.
    pub const fn index(self) -> usize {
        self as usize
    }
}
