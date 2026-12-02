use std::{collections::HashMap, mem};

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Color {
    const LEN: usize = 6;

    const fn parse(c: char) -> Option<Self> {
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

    /// Returns the distance from red ([`Self::R`]).
    const fn offset(self) -> usize {
        match self {
            Self::R => 0,
            Self::O => 1,
            Self::Y => 2,
            Self::G => 3,
            Self::B => 4,
            Self::V => 5,
        }
    }

    const fn distance_to(self, that: Self) -> usize {
        let this_offset = self.offset();
        let that_offset = that.offset();
        let minuend = if that_offset <= this_offset {
            that_offset + Self::LEN
        } else {
            that_offset
        };
        minuend - this_offset
    }
}

/// Converts the input characters to [`Color`]s.
///
/// # Errors
///
/// Returns the first char that cannot be parsed as a `Color`.
pub fn parse(input: &str) -> Result<Vec<Color>, char> {
    input.chars().map(|c| Color::parse(c).ok_or(c)).collect()
}

#[must_use]
pub fn solve_part1(input: &[Color]) -> usize {
    let mut last_color = Color::R;
    input.iter().fold(0, |answer, &color| {
        let last_color = mem::replace(&mut last_color, color);
        answer + last_color.distance_to(color)
    })
}

#[must_use]
fn count(input: &[Color]) -> HashMap<Color, usize> {
    let mut counts = HashMap::new();
    for &c in input {
        *counts.entry(c).or_default() += 1;
    }
    counts
}

#[must_use]
pub fn solve_part2(input: &[Color]) -> usize {
    let _counts = count(input);

    let rearranged = Vec::new();
    for _c in input {
        todo!();
    }

    solve_part1(&rearranged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solve_part1_works() {
        for (input, want) in [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ] {
            let input = parse(input).unwrap();
            assert_eq!(solve_part1(&input), want);
        }
    }

    #[test]
    fn solve_part2_works() {
        for (input, want) in [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            let input = parse(input).unwrap();
            assert_eq!(solve_part2(&input), want);
        }
    }
}
