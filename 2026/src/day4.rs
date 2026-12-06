use std::str::FromStr;

use crate::Color;

/// A sequence of colors.
type Rainbow = Vec<Color>;

pub struct Barcode(Vec<Option<Color>>);

impl Barcode {
    fn matches(&self, instructions: &[Color]) -> bool {
        !self
            .0
            .iter()
            .zip(instructions)
            .any(|(d, &c)| d.is_some_and(|d| d != c))
    }
}

impl FromStr for Barcode {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.chars().map(Color::parse).collect()))
    }
}

fn rainbows() -> impl Iterator<Item = Rainbow> {
    [].into_iter()
}

/// Returns the minimal sequence of instructions to print the barcode.
fn print(barcode: &Barcode) -> Vec<Color> {
    rainbows()
        .find(|r| barcode.matches(r))
        .expect("every barcode is solvable")
}

#[must_use]
pub fn solve_part_1(barcodes: &[Barcode]) -> Vec<Vec<Color>> {
    barcodes.iter().map(print).collect()
}

#[cfg(test)]
mod tests {
    use crate::color::ParseColors;

    use super::*;

    #[test]
    fn print_works() {
        for (barcode, want) in [("rgbrgbrgbr", "rgb"), ("?rv", "vr"), ("??b?????", "b")] {
            let Ok(barcode) = barcode.parse();
            let want = want.parse_colors().unwrap();
            assert_eq!(print(&barcode), want);
        }
    }

    #[test]
    #[ignore = "WIP"]
    fn solve_part_1_works() {
        let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        let barcodes: Vec<_> = input.lines().flat_map(Barcode::from_str).collect();
        let got = solve_part_1(&barcodes);
        assert_eq!(got.iter().map(Vec::len).sum::<usize>(), 16);
    }
}
