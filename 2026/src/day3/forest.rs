use std::{fmt, str::FromStr};

/// di, dj (Δ row, Δ column)
#[derive(Clone, Copy, Debug)]
pub struct Offset(isize, isize);

impl Offset {
    /// Rotates counterclockwise (⤾).
    ///
    /// Converts east and south comopnents to south and west, respectively.
    pub const fn rotate(self) -> Self {
        Self(self.1, -self.0)
    }
}

/// Row and column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Point(pub usize, pub usize);

impl Point {
    /// Returns `None` on `usize` to `isize` conversion failure.
    pub fn offset_from(self, that: Self) -> Option<Offset> {
        let [i1, j1, i0, j0] = [
            isize::try_from(self.0).ok()?,
            isize::try_from(self.1).ok()?,
            isize::try_from(that.0).ok()?,
            isize::try_from(that.1).ok()?,
        ];
        Some(Offset(i1 - i0, j1 - j0))
    }

    /// Returns `None` on un/signed type conversion failure.
    pub fn plus_offset(self, Offset(di, dj): Offset) -> Option<Self> {
        let [i, j] = [
            isize::try_from(self.0).ok()? + di,
            isize::try_from(self.1).ok()? + dj,
        ];
        Some(Self(i.try_into().ok()?, j.try_into().ok()?))
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Position {
    #[default]
    Ground,
    Tree,
}

impl Position {
    const fn from_char(c: char) -> Result<Self, char> {
        Ok(match c {
            '.' => Self::Ground,
            '#' => Self::Tree,
            _ => return Err(c),
        })
    }

    pub const fn is_tree(self) -> bool {
        matches!(self, Self::Tree)
    }
}

/// Grid.
pub struct Forest(Vec<Vec<Position>>);

impl Forest {
    #[must_use]
    pub const fn rows(&self) -> &Vec<Vec<Position>> {
        &self.0
    }

    #[must_use]
    pub fn get(&self, Point(i, j): Point) -> Option<Position> {
        self.0.get(i).and_then(|row| row.get(j)).copied()
    }

    pub fn points(&self) -> impl Iterator<Item = Point> {
        self.0
            .iter()
            .enumerate()
            .flat_map(|(i, row)| (0..row.len()).map(move |j| Point(i, j)))
    }

    pub fn has_tree_at(&self, p: Point) -> bool {
        self.get(p).is_some_and(Position::is_tree)
    }

    pub fn trees(&self) -> impl Iterator<Item = Point> {
        self.points().filter(|&p| self.has_tree_at(p))
    }
}

fn parse_row(line: &str) -> Result<Vec<Position>, char> {
    line.chars()
        .filter(|c| !c.is_whitespace())
        .map(Position::from_char)
        .collect()
}

fn parse_rows(input: &str) -> Result<Vec<Vec<Position>>, char> {
    input.trim().lines().map(parse_row).collect()
}

impl FromStr for Forest {
    type Err = char;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse_rows(s).map(Self)
    }
}

impl fmt::Display for Forest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.rows() {
            for pos in row {
                let c = match pos {
                    Position::Ground => '.',
                    Position::Tree => '#',
                };
                write!(f, "{c}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
