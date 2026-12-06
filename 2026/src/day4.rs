#![expect(dead_code, unused_variables, reason = "wip")]

use std::str::FromStr;

use crate::Color;

pub struct Barcode(Vec<Option<Color>>);

impl FromStr for Barcode {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.chars().map(Color::parse).collect()))
    }
}

/// Returns the minimal sequence of instructions to print the barcode.
fn print(barcode: &Barcode) -> Vec<Color> {
    todo!()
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
