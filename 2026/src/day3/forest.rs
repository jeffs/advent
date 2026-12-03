use std::str::FromStr;

pub enum Position {
    Ground,
    Tree,
}

/// Grid.
pub struct Forest(Vec<Vec<Position>>);

impl Position {
    const fn from_char(c: char) -> Result<Self, char> {
        Ok(match c {
            '.' => Self::Ground,
            '#' => Self::Tree,
            _ => return Err(c),
        })
    }
}

fn parse_row(line: &str) -> Result<Vec<Position>, char> {
    line.chars()
        .filter(|c| !c.is_whitespace())
        .map(Position::from_char)
        .collect()
}

fn parse_rows(input: &str) -> Result<Vec<Vec<Position>>, char> {
    input.trim().lines().map(parse_row).collect()
}

impl FromStr for Forest {
    type Err = char;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse_rows(s).map(Self)
    }
}
