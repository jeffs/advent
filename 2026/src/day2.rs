use std::mem;

const COLORS: &str = "roygbv";
const COLORS_LEN: usize = COLORS.len();

/// # Errors
///
/// If `input` contains an invalid color, returns that color char.
pub fn solve_part1(input: &str) -> Result<usize, char> {
    let mut offset = 0;
    input.chars().try_fold(0, |answer, waypoint| {
        let last_offset = mem::replace(&mut offset, COLORS.find(waypoint).ok_or(waypoint)?);
        let minuend = offset + if offset <= last_offset { COLORS_LEN } else { 0 };
        Ok(answer + minuend - last_offset)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solve_part1_works() {
        for (input, want) in [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ] {
            assert_eq!(solve_part1(input).unwrap(), want);
        }
    }
}
