pub fn hello() -> &'static str {
    "Hello, Advent of Code 2026."
}

pub mod day1 {
    use std::{collections::BTreeMap, num::ParseIntError};

    type Output = [u32; 3];

    pub fn parse(input: &str) -> Result<Vec<u32>, ParseIntError> {
        input.split_ascii_whitespace().map(str::parse).collect()
    }

    pub fn solve(ids: &[u32]) -> Result<Output, &'static str> {
        let mut counts = BTreeMap::<u32, usize>::new();
        for &id in ids {
            *counts.entry(id).or_default() += 1;
        }

        let mut counts = counts.into_iter().collect::<Vec<_>>();
        counts.sort_by_key(|&(_, v)| v);

        let &[.., (a, _), (b, _), (c, _)] = &counts[..] else {
            return Err("expected at least three IDs");
        };

        Ok([a, b, c])
    }

    pub fn render(out: Output) -> String {
        out.into_iter().product::<u32>().to_string()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &[u32] = &[
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        #[test]
        fn parse_works() {
            let input = "57 57 55 57 76 78 57 45 43 78 43 76 43 78 57 45 57 76 43 43 76";
            assert_eq!(parse(input).unwrap(), INPUT);
        }

        fn sort_reverse(mut out: Output) -> Output {
            out.sort_unstable();
            out.reverse();
            out
        }

        #[test]
        fn solve_works() {
            assert_eq!(sort_reverse(solve(INPUT).unwrap()), [76, 57, 43]);
        }

        #[test]
        fn render_works() {
            assert_eq!(render([76, 57, 43]), "186276");
        }
    }
}
