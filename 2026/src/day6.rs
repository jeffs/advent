//! <https://adventofcode.com/2026/day/6>

#![expect(unused, reason = "wip")]

mod graph;
mod instruction;
mod light;
mod manual;

use std::{collections::BTreeSet as Set, fmt, mem, num::ParseIntError, str::FromStr};

use graph::Graph;
pub use instruction::ParseInstructionError;
pub use light::{Light, ParseLightError};
pub use manual::InstructionManual;

#[must_use]
pub fn solve_part1(manual: &InstructionManual) -> Light {
    // While there's more than one light in the grid:
    //   Find a corner.
    //   Choose one of its borders.
    //   Four times:
    //     Walk the border until we hit another corner.
    //     Walk the other corner's other border until we hit another corner.
    //   Remove the walked lights (corners and borders) from the graph.
    // The remaining light (if any) is the center of the grid.
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    fn map(connections: &[(u32, &[u32])]) -> InstructionManual {
        // InstructionManual {
        //     connections: connections
        //         .iter()
        //         .map(|&(this, those)| (Light(this), those.iter().copied().map(Light).collect()))
        //         .collect(),
        // }
        todo!()
    }

    #[test]
    fn parse_part1_works() {
        // 4--9--2
        // |  |  |
        // 1--6--5
        // |  |  |
        // 3--8--7
        let want = map(&[
            (4, &[9, 1]),
            (9, &[2, 6, 4]),
            (2, &[5, 9]),
            (1, &[4, 6, 3]),
            (6, &[9, 5, 8, 1]),
            (5, &[2, 7, 6]),
            (3, &[1, 8]),
            (8, &[6, 7, 3]),
            (7, &[5, 8]),
        ]);
        let got = INPUT.parse::<InstructionManual>().unwrap();
        assert_eq!(got, want, "{got}");
    }

    #[test]
    fn solve_part1_works() {
        let manual = INPUT.parse().unwrap();
        assert_eq!(solve_part1(&manual), Light(6));
    }
}
