use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// Append
    App(u32),
    /// Multiply
    Mul(u32),
    /// Divide (truncating)
    Div(u32),
    /// Multiply
    Rep(u32, u32),
    /// Octal
    Oct,
    /// Backspace: Remove the rightmost digit.
    Bksp,
}

impl Button {
    fn parse(s: &str) -> Option<Self> {
        let s = s.strip_circumfix('[', ']')?;
        Some(if s == "oct" {
            Self::Oct
        } else if s == "bksp" {
            Self::Bksp
        } else if let Some((a, b)) = s.split_once("->") {
            Self::Rep(a.parse().ok()?, b.parse().ok()?)
        } else if let Some(a) = s.strip_prefix('/') {
            Self::Div(a.parse().ok()?)
        } else if let Some(a) = s.strip_prefix('*') {
            Self::Mul(a.parse().ok()?)
        } else {
            Self::App(s.parse().ok()?)
        })
    }

    /// Returns the result of pressing the button on the old value.
    ///
    /// # Panics
    ///
    /// Panics on overflow in "->" (replacement) or "oct"  operations.
    fn press(self, old: u32) -> u32 {
        match self {
            Self::App(a) => old * 10 + a,
            Self::Mul(a) => old * a,
            Self::Div(a) => old / a,
            // TODO: divmod 10 instead of string conversion.
            Self::Rep(a, b) => old
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .expect("Rep"),
            Self::Oct => format!("{old:o}").parse().expect("Oct"),
            Self::Bksp => old / 10,
        }
    }
}

type Set = HashSet<u32>;

fn next(set: &Set, button: Button) -> Set {
    set.iter().map(|&n| button.press(n)).collect()
}

/// Parses the input into a sequence of buttons.
///
/// # Errors
///
/// Returns an error if the input cannot be parsed.
pub fn parse(input: &str) -> Result<Vec<Button>, &str> {
    if input.is_empty() {
        return Ok(vec![]);
    }
    input
        .trim()
        .split_inclusive(']')
        .map(str::trim)
        .map(|s| Button::parse(s).ok_or(s))
        .collect()
}

#[must_use]
pub fn solve_part1_imp(buttons: &[Button], max_presses: usize) -> HashSet<u32> {
    let mut set = Set::from([0]);
    for _ in 0..max_presses {
        let new = buttons.iter().flat_map(|&b| next(&set, b)).collect::<Set>();
        set.extend(new);
    }
    set
}

#[must_use]
pub fn solve_part1(buttons: &[Button]) -> HashSet<u32> {
    solve_part1_imp(buttons, 3)
}

/// Converts structured solver output to a scalar answer.
#[must_use]
pub fn summarize(numbers: impl IntoIterator<Item = u32>) -> u32 {
    numbers.into_iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_works() {
        use Button::{App, Bksp, Div, Mul, Oct, Rep};
        let buttons = parse("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();
        assert_eq!(buttons, [App(9), Mul(9), Div(2), Rep(1, 9), Oct, Bksp]);
        assert_eq!(solve_part1_imp(&buttons, 0), Set::from([0]));
        assert_eq!(solve_part1_imp(&buttons, 1), Set::from([0, 9]));
        assert_eq!(summarize(solve_part1_imp(&buttons, 3)), 4268);
    }
}
