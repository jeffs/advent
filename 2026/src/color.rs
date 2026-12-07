use std::fmt;

#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq)]
pub enum Color {
    #[default]
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Color {
    pub const LEN: usize = 6;
    pub const ALL: [Self; Self::LEN] = [Self::R, Self::O, Self::Y, Self::G, Self::B, Self::V];
    pub const FIRST: Self = Self::R;
    pub const LAST: Self = Self::V;

    #[must_use]
    pub const fn parse(c: char) -> Option<Self> {
        Some(match c {
            'r' => Self::R,
            'o' => Self::O,
            'y' => Self::Y,
            'g' => Self::G,
            'b' => Self::B,
            'v' => Self::V,
            _ => return None,
        })
    }

    #[must_use]
    pub const fn successor(self) -> Option<Self> {
        Some(match self {
            Self::R => Self::O,
            Self::O => Self::Y,
            Self::Y => Self::G,
            Self::G => Self::B,
            Self::B => Self::V,
            Self::V => return None,
        })
    }
}

pub struct DisplayColors<'a>(&'a [Color]);

pub trait Display {
    fn display(&self) -> DisplayColors<'_>;
}

impl Display for [Color] {
    fn display(&self) -> DisplayColors<'_> {
        DisplayColors(self)
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = match self {
            Self::R => 'r',
            Self::O => 'o',
            Self::Y => 'y',
            Self::G => 'g',
            Self::B => 'b',
            Self::V => 'v',
        };
        write!(f, "{c}")
    }
}

impl fmt::Display for DisplayColors<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for c in self.0 {
            write!(f, "{c}")?;
        }
        Ok(())
    }
}

pub trait ParseColors {
    /// Converts each input character to a [`Color`]s.
    ///
    /// # Errors
    ///
    /// Returns the first char that cannot be parsed as a `Color`.
    fn parse_colors(&self) -> Result<Vec<Color>, char>;
}

impl<S: AsRef<str>> ParseColors for S {
    fn parse_colors(&self) -> Result<Vec<Color>, char> {
        self.as_ref()
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(|c| Color::parse(c).ok_or(c))
            .collect()
    }
}
