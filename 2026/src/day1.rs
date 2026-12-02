use std::{collections::BTreeMap, num::ParseIntError};

const OUTPUT_LEN: usize = 3;

pub type Output = [i32; OUTPUT_LEN];

/// # Errors
///
/// Returns an error unless input is a sequence of whitespace-separated base 10
/// integers that each fit in `i32`.
pub fn parse(input: &str) -> Result<Vec<i32>, ParseIntError> {
    input.split_ascii_whitespace().map(str::parse).collect()
}

#[must_use]
pub fn sort_by_frequency(ids: &[i32]) -> Vec<i32> {
    let mut counts = BTreeMap::<i32, usize>::new();
    for &id in ids {
        *counts.entry(id).or_default() += 1;
    }
    let mut counts = counts.into_iter().collect::<Vec<_>>();
    counts.sort_by_key(|&(_, v)| v);
    counts.iter().map(|&(k, _)| k).collect()
}

/// # Errors
///
/// Returns an error if `ids` is shorter than [`Output`].
pub fn solve_part1(ids: &[i32]) -> Result<Output, &'static str> {
    sort_by_frequency(ids)
        .last_chunk::<OUTPUT_LEN>()
        .ok_or("expected at least three IDs")
        .copied()
}

/// # Errors
///
/// Returns an error if `ids` is shorter than [`Output`].
pub fn solve_part2(ids: &[i32]) -> Result<Output, &'static str> {
    sort_by_frequency(ids)
        .first_chunk::<OUTPUT_LEN>()
        .ok_or("expected at least three IDs")
        .copied()
}

#[must_use]
pub fn render(out: Output) -> String {
    out.into_iter().product::<i32>().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &[i32] = &[
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    #[test]
    fn parse_works() {
        let input = "57 57 55 57 76 78 57 45 43 78 43 76 43 78 57 45 57 76 43 43 76";
        assert_eq!(parse(input).unwrap(), INPUT);
    }

    #[test]
    fn solve_part1_works() {
        let mut got = solve_part1(INPUT).unwrap();
        got.sort_unstable();
        assert_eq!(got, [43, 57, 76]);
    }

    #[test]
    fn solve_part2_works() {
        let mut got = solve_part2(INPUT).unwrap();
        got.sort_unstable();
        assert_eq!(got, [45, 55, 78]);
    }

    #[test]
    fn render_works() {
        assert_eq!(render([76, 57, 43]), "186276");
    }
}
