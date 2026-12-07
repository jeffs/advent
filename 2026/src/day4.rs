use std::{fmt, str::FromStr};

use crate::Color;

#[derive(Clone)]
pub struct Barcode(Vec<Option<Color>>);

impl Barcode {
    fn parse(s: &str) -> Self {
        Self(s.chars().map(Color::parse).collect())
    }

    fn colors(&self) -> impl Iterator<Item = Option<Color>> {
        self.0.iter().copied()
    }

    const fn len(&self) -> usize {
        self.0.len()
    }
}

impl FromStr for Barcode {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::parse(s))
    }
}

impl fmt::Display for Barcode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|c| match c {
            Some(c) => c.fmt(f),
            None => '?'.fmt(f),
        })
    }
}

pub fn parse_input1(s: &str) -> Vec<Barcode> {
    s.lines().flat_map(Barcode::from_str).collect()
}

#[must_use]
pub fn parse_input2(s: &str) -> Barcode {
    Barcode::parse(&s.lines().collect::<String>())
}

/// Returns an equivalent barcode of the specified length.
///
/// In other words: Any sequence of instructions that satisfies the specified
/// barcode also satisfies the returned barcode.
///
/// Returns `None` if there is no equivalent barcode of the specified length.
fn shrink(barcode: &Barcode, len: usize) -> Option<Barcode> {
    if len == barcode.len() {
        return Some(barcode.clone());
    }
    debug_assert!(len < barcode.len(), "not a shrink");
    let mut constraints = vec![None; len];
    for (index, color) in barcode.colors().enumerate() {
        if let Some(color) = color
            && let Some(constraint) = constraints.get_mut(index % len)
        {
            match constraint {
                None => *constraint = Some(color),
                Some(conflict) if *conflict != color => return None,
                Some(_) => (),
            }
        }
    }
    Some(Barcode(constraints))
}

/// Returns the minimal sequence of instructions to print the barcode.
fn find(barcode: &Barcode) -> Vec<Color> {
    for len in 1..=barcode.len() {
        let Some(constraints) = shrink(barcode, len) else {
            continue;
        };
        return constraints
            .0
            .iter()
            .copied()
            .map(Option::unwrap_or_default)
            .collect();
    }
    unreachable!("every barcode is solvable")
}

/// Returns minimal sequences to print the barcodes.
#[must_use]
pub fn solve_part1(barcodes: &[Barcode]) -> Vec<Vec<Color>> {
    barcodes.iter().map(find).collect()
}

/// Returns the minimal sequence to print the barcode.
#[must_use]
pub fn solve_part2(barcode: &Barcode) -> Vec<Color> {
    find(barcode)
}

/// Converts a part 1 structured solution to a scalar answer.
///
/// ```
/// # use advent2026::{day4, Color};
/// # let barcodes = [];
/// let structured: Vec<Vec<Color>> = day4::solve_part1(&barcodes);
/// let scalar: usize = day4::summarize(&structured);
/// ```
pub fn summarize(instructions: &[Vec<Color>]) -> usize {
    instructions.iter().map(Vec::len).sum()
}

#[cfg(test)]
mod tests {
    use crate::color::ParseColors;

    use super::*;

    #[test]
    fn find_works() {
        for (barcode, want) in [("rgbrgbrgbr", "rgb"), ("?rv", "vr"), ("??b?????", "b")] {
            let Ok(barcode) = barcode.parse();
            let want = want.parse_colors().unwrap();
            assert_eq!(find(&barcode), want);
        }

        for (barcode, want) in [("o??v???y", 5), ("??bg?v??", 4), ("???", 1)] {
            let Ok(barcode) = barcode.parse();
            assert_eq!(find(&barcode).len(), want);
        }
    }

    #[test]
    fn solve_part1_works() {
        let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        let barcodes: Vec<_> = input.lines().map(Barcode::parse).collect();
        assert_eq!(summarize(&solve_part1(&barcodes)), 16);
    }

    #[test]
    fn solve_part2_works() {
        let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        let barcode = Barcode::parse(input);
        assert_eq!(solve_part2(&barcode).len(), 16);
    }
}
