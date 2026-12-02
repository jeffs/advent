pub fn hello() -> &'static str {
    "Hello, Advent of Code 2026."
}

pub mod day1 {
    use std::num::ParseIntError;

    type Output = [u32; 3];

    pub fn parse(input: &str) -> Result<Vec<u32>, ParseIntError> {
        input.split_ascii_whitespace().map(str::parse).collect()
    }

    pub fn solve(_ids: &[u32]) -> Result<Output, &'static str> {
        todo!()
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

        #[test]
        fn solve_works() {
            assert_eq!(solve(INPUT).unwrap(), [76, 57, 43]);
        }

        #[test]
        fn render_works() {
            assert_eq!(render([76, 57, 43]), "186276");
        }
    }
}
