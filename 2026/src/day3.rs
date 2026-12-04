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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Square2 {
    /// Row and coloumn of top left corner.
    pub north_west: (usize, usize),
    /// Row and coloumn of bottom right corner.
    pub south_east: (usize, usize),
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
    for (north, top_row) in rows.iter().enumerate() {
        for (west, east) in
            (0..top_row.len()).flat_map(|j| (j + 1..top_row.len()).map(move |k| (j, k)))
        {
            if row_has_trees_at(top_row, west, east)
                && let size = east - west
                && rows
                    .get(north + size)
                    .is_some_and(|bottom_row| row_has_trees_at(bottom_row, west, east))
            {
                squares.push(Square { north, west, size });
            }
        }
    }
    squares
}

#[must_use]
pub fn solve_part2(forest: &Forest) -> Vec<Square2> {
    let squares = vec![];
    // Quadratic (O(N²)). So sue me.
    for (p, q) in forest.trees().zip(forest.trees()) {
        let Ok(pq) = q.offset_from(p) else {
            continue;
        };
        let _rot = pq.flip();
        todo!()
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

    #[test]
    fn solve_part2_works_on_big_one() {
        let forest = "....#..\n.......\n#......\n.......\n......#\n.......\n..#...."
            .parse()
            .unwrap();
        assert_eq!(solve_part2(&forest).len(), 1);
    }

    #[test]
    fn solve_part2_works() {
        for (forest, want) in [
            (".#...\n....#\n.....\n#....\n...#.", [0, 1, 4, 3]),
            ("..#..\n.....\n#...#\n.....\n..#..", [0, 2, 4, 2]),
        ]
        .map(|(input, [north, west, south, east])| {
            let forest = input.parse().unwrap();
            let square = Square2 {
                north_west: (north, west),
                south_east: (south, east),
            };
            (forest, [square])
        }) {
            assert_eq!(solve_part2(&forest), want);
        }

        for (forest, want) in [
            ("..#..\n.....\n#...#\n.....\n..#..", 1),
            (
                "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
                1,
            ),
            (".#...\n....#\n.....\n#....\n...#.", 6),
            ("..#..\n.....\n#...#\n.....\n..#..", 6),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
        ]
        .map(|(input, len)| {
            let forest = input.parse().unwrap();
            (forest, len)
        }) {
            assert_eq!(solve_part2(&forest).len(), want);
        }
    }
}
