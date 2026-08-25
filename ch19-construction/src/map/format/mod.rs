//! The map file format, and the parser that turns a map file into
//! [`MapData`].
//!
//! A map is a plain text file: one character per cell, one line per row,
//! with the first line being the northern edge of the map. Lines starting
//! with `#` are comments and empty lines are ignored, so a map can carry its
//! own legend. See `assets/maps/crossing.map` for an example.
//!
//! | Symbol | Meaning                |
//! |--------|------------------------|
//! | `.`    | ground                 |
//! | `T`    | purple forest          |
//! | `M`    | mushroom forest        |
//! | `~`    | liquid canal           |
//! | `#`    | ice                    |
//! | `r`    | red rock               |
//! | `b`    | blue rock              |
//! | `x`    | cactus                 |
//! | `c`    | crystal deposit        |
//! | `C`    | rich crystal deposit   |
//! | `1`    | start of player 1      |
//! | `2`    | start of player 2      |
//!
//! The parser itself only uses the standard library (plus `UVec2`): it
//! does not need a running Bevy app.

mod error;

use bevy::ecs::resource::Resource;
use bevy::math::UVec2;

pub use error::MapError;

/// What the ground of a cell is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terrain {
    Ground,
    Forest,
    MushroomForest,
    Canal,
    Ice,
}

impl Terrain {
    /// Canals and ice are liquid: hovering units can cross them.
    pub fn is_liquid(self) -> bool {
        matches!(self, Terrain::Canal | Terrain::Ice)
    }
}

/// Things standing on a cell of ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prop {
    RedRock,
    BlueRock,
    Cactus,
    Crystals,
    RichCrystals,
}

/// Number of players a map must have a start position for.
pub const PLAYER_COUNT: usize = 2;

/// A parsed map.
///
/// Cells are addressed with `UVec2` coordinates: `x` grows towards the east
/// and `y` towards the north, so `(0, 0)` is the south-west corner. This is
/// the same orientation as Bevy's world coordinates, where `y` points up.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct MapData {
    pub size: UVec2,
    /// The terrain of every cell, row by row, starting from the south.
    terrain: Vec<Terrain>,
    /// The props and the cell they stand on. Their cells are ground.
    pub props: Vec<(UVec2, Prop)>,
    /// Start position of every player: index 0 is player 1.
    pub starts: [UVec2; PLAYER_COUNT],
}

impl MapData {
    /// The terrain of a cell. Panics if the cell is outside the map.
    pub fn terrain(&self, cell: UVec2) -> Terrain {
        assert!(
            cell.x < self.size.x && cell.y < self.size.y,
            "{cell} is outside the map"
        );
        self.terrain[(cell.y * self.size.x + cell.x) as usize]
    }

    /// Parses the text of a map file.
    pub fn parse(text: &str) -> Result<MapData, MapError> {
        let rows = grid_rows(text);
        let Some(&(_, first_row)) = rows.first() else {
            return Err(MapError::Empty);
        };
        let mut parser = Parser::new(first_row.chars().count(), rows.len());
        for (row_index, &(line, row)) in rows.iter().enumerate() {
            parser.read_row(row_index, line, row)?;
        }
        parser.finish()
    }
}

/// The grid lines of a map file, each with its line number in the file, so
/// errors can point at the right place. Comments and empty lines are left
/// out.
fn grid_rows(text: &str) -> Vec<(usize, &str)> {
    text.lines()
        .enumerate()
        .map(|(index, line)| (index + 1, line.trim_end()))
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

/// A map being read, one grid row at a time.
struct Parser {
    width: usize,
    height: usize,
    terrain: Vec<Terrain>,
    props: Vec<(UVec2, Prop)>,
    starts: [Option<UVec2>; PLAYER_COUNT],
}

impl Parser {
    fn new(width: usize, height: usize) -> Self {
        Parser {
            width,
            height,
            terrain: vec![Terrain::Ground; width * height],
            props: Vec::new(),
            starts: [None; PLAYER_COUNT],
        }
    }

    /// Reads one grid row: `row_index` counts the rows from the top, `line`
    /// is the row's line number in the file.
    fn read_row(
        &mut self,
        row_index: usize,
        line: usize,
        row: &str,
    ) -> Result<(), MapError> {
        let found = row.chars().count();
        if found != self.width {
            return Err(MapError::RowLength {
                line,
                expected: self.width,
                found,
            });
        }
        // The first row of the file is the northernmost one.
        let y = (self.height - 1 - row_index) as u32;
        for (x, symbol) in row.chars().enumerate() {
            let symbol = read_symbol(symbol, line, x + 1)?;
            let terrain = self.place(UVec2::new(x as u32, y), symbol, line)?;
            self.terrain[y as usize * self.width + x] = terrain;
        }
        Ok(())
    }

    /// Records the prop or start position on `cell`, and returns the
    /// terrain of the cell.
    fn place(
        &mut self,
        cell: UVec2,
        symbol: Symbol,
        line: usize,
    ) -> Result<Terrain, MapError> {
        match symbol {
            Symbol::Terrain(kind) => Ok(kind),
            Symbol::Prop(prop) => {
                self.props.push((cell, prop));
                Ok(Terrain::Ground)
            }
            Symbol::Start(player) => {
                let start = &mut self.starts[player - 1];
                if start.is_some() {
                    return Err(MapError::DuplicateStart { line, player });
                }
                *start = Some(cell);
                Ok(Terrain::Ground)
            }
        }
    }

    /// The finished map, once every player has a start position.
    fn finish(self) -> Result<MapData, MapError> {
        Ok(MapData {
            size: UVec2::new(self.width as u32, self.height as u32),
            terrain: self.terrain,
            props: self.props,
            starts: check_starts(self.starts)?,
        })
    }
}

/// What one character of a map file stands for.
enum Symbol {
    Terrain(Terrain),
    Prop(Prop),
    /// The start of player 1 or 2.
    Start(usize),
}

/// Reads the character at `line` and `column` of the file.
fn read_symbol(
    symbol: char,
    line: usize,
    column: usize,
) -> Result<Symbol, MapError> {
    Ok(match symbol {
        '.' => Symbol::Terrain(Terrain::Ground),
        'T' => Symbol::Terrain(Terrain::Forest),
        'M' => Symbol::Terrain(Terrain::MushroomForest),
        '~' => Symbol::Terrain(Terrain::Canal),
        '#' => Symbol::Terrain(Terrain::Ice),
        'r' => Symbol::Prop(Prop::RedRock),
        'b' => Symbol::Prop(Prop::BlueRock),
        'x' => Symbol::Prop(Prop::Cactus),
        'c' => Symbol::Prop(Prop::Crystals),
        'C' => Symbol::Prop(Prop::RichCrystals),
        '1' => Symbol::Start(1),
        '2' => Symbol::Start(2),
        _ => {
            return Err(MapError::UnknownSymbol {
                line,
                column,
                symbol,
            });
        }
    })
}

/// Every player must have a start position.
fn check_starts(
    starts: [Option<UVec2>; PLAYER_COUNT],
) -> Result<[UVec2; PLAYER_COUNT], MapError> {
    let mut checked = [UVec2::ZERO; PLAYER_COUNT];
    for (index, start) in starts.into_iter().enumerate() {
        checked[index] =
            start.ok_or(MapError::MissingStart { player: index + 1 })?;
    }
    Ok(checked)
}
