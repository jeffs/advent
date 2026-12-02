use std::{collections::HashMap, num::ParseIntError};

const OUTPUT_LEN: usize = 3;

#[derive(Clone, Debug)]
pub struct Output {
    pub ids: [i32; OUTPUT_LEN],
    pub product: i32,
}

impl PartialEq for Output {
    fn eq(&self, other: &Self) -> bool {
        self.product == other.product && {
            let mut these_ids = self.ids;
            let mut other_ids = other.ids;
            these_ids.sort_unstable();
            other_ids.sort_unstable();
            these_ids == other_ids
        }
    }
}

/// # Errors
///
/// Returns an error unless input is a sequence of whitespace-separated base 10
/// integers that each fit in `i32`.
pub fn parse(input: &str) -> Result<Vec<i32>, ParseIntError> {
    input.split_ascii_whitespace().map(str::parse).collect()
}

#[must_use]
fn sort_by_frequency(ids: &[i32]) -> Vec<i32> {
    let mut counts = HashMap::<i32, usize>::new();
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
    let ids = sort_by_frequency(ids)
        .last_chunk::<OUTPUT_LEN>()
        .ok_or("expected at least three IDs")
        .copied()?;
    let product = ids.iter().product();
    Ok(Output { ids, product })
}

/// # Errors
///
/// Returns an error if `ids` is shorter than [`Output`].
pub fn solve_part2(ids: &[i32]) -> Result<Output, &'static str> {
    let ids = sort_by_frequency(ids)
        .first_chunk::<OUTPUT_LEN>()
        .ok_or("expected at least three IDs")
        .copied()?;
    let product = ids.iter().product();
    Ok(Output { ids, product })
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
        let want = Output {
            product: 186_276,
            ids: [76, 57, 43],
        };
        assert_eq!(solve_part1(INPUT).unwrap(), want);
    }

    #[test]
    fn solve_part2_works() {
        let want = Output {
            product: 193_050,
            ids: [45, 78, 55],
        };
        assert_eq!(solve_part2(INPUT).unwrap(), want);
    }
}
