use std::{collections::HashMap, fmt::Write, mem};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Color {
    const LEN: usize = 6;

    const fn parse(c: char) -> Option<Self> {
        Some(match c {
            'r' => Self::R,
            'o' => Self::O,
            'y' => Self::Y,
            'g' => Self::G,
            'b' => Self::B,
            'v' => Self::V,
            _ => return None,
        })
    }

    /// Returns the distance from red ([`Self::R`]).
    const fn offset(self) -> usize {
        match self {
            Self::R => 0,
            Self::O => 1,
            Self::Y => 2,
            Self::G => 3,
            Self::B => 4,
            Self::V => 5,
        }
    }

    const fn distance_to(self, that: Self) -> usize {
        let this_offset = self.offset();
        let that_offset = that.offset();
        let minuend = if that_offset <= this_offset {
            that_offset + Self::LEN
        } else {
            that_offset
        };
        minuend - this_offset
    }

    const fn farthest(self) -> [Self; Self::LEN] {
        use Color::{B, G, O, R, V, Y};
        match self {
            R => [R, V, B, G, Y, O],
            O => [O, R, V, B, G, Y],
            Y => [Y, O, R, V, B, G],
            G => [G, Y, O, R, V, B],
            B => [B, G, Y, O, R, V],
            V => [V, B, G, Y, O, R],
        }
    }
}

#[must_use]
pub fn render(colors: &[Color]) -> String {
    let mut s = String::new();
    for c in colors {
        write!(s, "{c:?}").unwrap_or_else(|e| unreachable!("writing to string: {e}"));
    }
    s.to_lowercase()
}

/// Converts the input characters to [`Color`]s.
///
/// # Errors
///
/// Returns the first char that cannot be parsed as a `Color`.
pub fn parse(input: &str) -> Result<Vec<Color>, char> {
    input.chars().map(|c| Color::parse(c).ok_or(c)).collect()
}

#[must_use]
pub fn solve_part1(input: &[Color]) -> usize {
    let mut last_color = Color::R;
    input.iter().fold(0, |answer, &color| {
        let last_color = mem::replace(&mut last_color, color);
        answer + last_color.distance_to(color)
    })
}

#[must_use]
fn count(input: &[Color]) -> HashMap<Color, usize> {
    let mut counts = HashMap::new();
    for &c in input {
        *counts.entry(c).or_default() += 1;
    }
    counts
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part2Output {
    pub colors: Vec<Color>,
    pub distance: usize,
}

#[must_use]
pub fn solve_part2(input: &[Color]) -> Part2Output {
    let mut counts = count(input);
    let mut last = Color::R;
    let mut colors = vec![]; // rearranged
    while let Some(found) = last.farthest().into_iter().find(|k| {
        counts
            .get_mut(k)
            .is_some_and(|v| mem::replace(v, v.saturating_sub(1)) > 0)
    }) {
        colors.push(found);
        last = found;
    }
    Part2Output {
        distance: solve_part1(&colors),
        colors,
    }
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
            let input = parse(input).unwrap();
            assert_eq!(solve_part1(&input), want);
        }
    }

    #[test]
    fn solve_part2_works() {
        for (input, want) in
            [("rybryb", "rrbbyy", 32), ("vrvbvg", "rvvvbg", 33)].map(|(input, colors, distance)| {
                let colors = parse(colors).unwrap();
                (parse(input).unwrap(), Part2Output { colors, distance })
            })
        {
            assert_eq!(solve_part2(&input), want);
        }

        for (input, want) in [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            let input = parse(input).unwrap();
            assert_eq!(solve_part2(&input).distance, want);
        }
    }
}
