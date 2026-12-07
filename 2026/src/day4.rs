use std::{fmt, iter, str::FromStr};

use crate::Color;

/// A sequence of colors.
type Rainbow = Vec<Color>;

pub struct Barcode(Vec<Option<Color>>);

impl Barcode {
    fn matches(&self, colors: &[Color]) -> bool {
        !self
            .0
            .iter()
            .zip(colors.iter().cycle())
            .any(|(d, &c)| d.is_some_and(|d| d != c))
    }

    fn parse(s: &str) -> Self {
        Self(s.chars().map(Color::parse).collect())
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

/// Returns all possible sequences of colors, in order of increasing length.
fn rainbows() -> impl Iterator<Item = Rainbow> {
    iter::successors(Some(vec![Color::FIRST]), |colors| {
        let Some(pos) = colors.iter().rposition(|&c| c != Color::LAST) else {
            return Some(vec![Color::FIRST; colors.len() + 1]);
        };
        let colors = (0..pos)
            .map(|i| colors.get(i).copied())
            .chain(iter::once(colors.get(pos).and_then(|c| c.successor())))
            .flatten()
            .chain(iter::repeat_n(Color::FIRST, colors.len() - pos - 1))
            .collect();
        Some(colors)
    })
}

/// Returns the minimal sequence of instructions to print the barcode.
fn find(barcode: &Barcode) -> Vec<Color> {
    rainbows()
        .find(|r| barcode.matches(r))
        .expect("every barcode is solvable")
}

/// Returns minimal sequences to print the barcodes.
///
/// # TODO
///
/// - [ ] Check all barcodes per rainbow, rather than all rainbows per barcode.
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
    fn rainbows_works() {
        let want = [
            "r", "o", "y", "g", "b", "v", "rr", "ro", "ry", "rg", "rb", "rv", "or",
        ]
        .map(|s| s.parse_colors().unwrap());
        let got: Vec<_> = rainbows().take(want.len()).collect();
        assert_eq!(got, want);
    }

    #[test]
    fn barcode_matches_works() {
        for (barcode, colors, want) in [
            ("rgbrgbrgbr", "r", false),
            ("rgbrgbrgbr", "rgb", true),
            ("o??v???y", "ovyvo", true),
            ("??bg?v??", "bvbg", true),
            ("??b?????", "b", true),
            ("???", "r", true),
        ] {
            let Ok(barcode) = barcode.parse::<Barcode>();
            assert_eq!(
                barcode.matches(&colors.parse_colors().unwrap()),
                want,
                "{barcode}.matches({colors})",
            );
        }
    }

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
