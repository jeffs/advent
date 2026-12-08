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
            Self::Rep(a, b) if old == 0 && a == 0 => b,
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

/// Each layer is reachable from some node in the previous layer.
///
/// The set of "reachable" numbers is ultimately the leaves of the graph; that
/// is, the final layer.
type Layer = HashSet<u32>;

#[must_use]
fn next_layer(layer: &Layer, button: Button) -> Layer {
    layer.iter().map(|&n| button.press(n)).collect()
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
pub fn solve_part1(buttons: &[Button]) -> HashSet<u32> {
    let mut layer = [0].into();
    for &button in buttons {
        layer = next_layer(&layer, button);
    }
    layer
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
    fn parse_works() {
        use Button::{App, Bksp, Div, Mul, Oct, Rep};
        let got = parse("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();
        let want = [App(9), Mul(9), Div(2), Rep(1, 9), Oct, Bksp];
        assert_eq!(got, want);
    }

    #[test]
    fn solve_part1_works() {
        let buttons = parse("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();
        assert_eq!(summarize(solve_part1(&buttons)), 4268);
    }
}
