#![expect(dead_code, reason = "WIP")]

mod forest;

pub use forest::Forest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Square {
    /// Grid row.
    pub north: usize,
    /// Grid column.
    pub west: usize,
    /// Side length.
    pub size: usize,
}

#[must_use]
pub fn solve_part1(_forest: Forest) -> Vec<Square> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solve_part1_works() {
        for (input, want) in [
            ("#...#\n.....\n.....\n.....\n#...#", [(0, 0, 4)]),
            (".#..#\n.....\n.....\n.#..#\n.....", [(0, 1, 3)]),
        ]
        .map(|(input, squares)| {
            (
                input.parse().unwrap(),
                squares.map(|(north, west, size)| Square { north, west, size }),
            )
        }) {
            assert_eq!(solve_part1(input), want);
        }
    }
}
