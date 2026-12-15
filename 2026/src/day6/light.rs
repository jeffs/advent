use std::{fmt, num, str};

#[derive(Debug)]
pub enum ParseLightError {
    ParseInt(num::ParseIntError),
}

impl From<num::ParseIntError> for ParseLightError {
    fn from(value: num::ParseIntError) -> Self {
        Self::ParseInt(value)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Light(pub u32);

impl str::FromStr for Light {
    type Err = ParseLightError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(s.parse().map(Self)?)
    }
}

impl fmt::Display for Light {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
