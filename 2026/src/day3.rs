mod forest;

pub use forest::Forest;

use crate::day3::forest::Position;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Square {
    /// Grid row.
    pub north: usize,
    /// Grid column.
    pub west: usize,
    /// Side length.
    pub size: usize,
}

fn row_has_tree_at(row: &[Position], j: usize) -> bool {
    row.get(j).copied().is_some_and(Position::is_tree)
}

fn row_has_trees_at(row: &[Position], j: usize, k: usize) -> bool {
    row_has_tree_at(row, j) && row_has_tree_at(row, k)
}

#[must_use]
pub fn solve_part1(forest: &Forest) -> Vec<Square> {
    let mut squares = vec![];
    let rows = forest.rows();
    for (north, row) in rows.iter().enumerate() {
        for (west, east) in (0..row.len()).flat_map(|j| (j + 1..row.len()).map(move |k| (j, k))) {
            if row_has_trees_at(row, west, east)
                && let size = east - west
                && rows
                    .get(north + size)
                    .is_some_and(|row| row_has_trees_at(row, west, east))
            {
                squares.push(Square { north, west, size });
            }
        }
    }
    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solve_part1_works() {
        for (forest, want) in [
            ("#...#\n.....\n.....\n.....\n#...#", [(0, 0, 4)]),
            (".#..#\n.....\n.....\n.#..#\n.....", [(0, 1, 3)]),
        ]
        .map(|(input, squares)| {
            let forest = input.parse().unwrap();
            let squares = squares.map(|(north, west, size)| Square { north, west, size });
            (forest, squares)
        }) {
            assert_eq!(solve_part1(&forest), want);
        }
    }
}
