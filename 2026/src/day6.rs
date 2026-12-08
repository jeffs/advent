#![expect(unused, reason = "wip")]

use std::{num::ParseIntError, str::FromStr};

pub enum ParseLightError {
    ParseInt(ParseIntError),
}

impl From<ParseIntError> for ParseLightError {
    fn from(value: ParseIntError) -> Self {
        Self::ParseInt(value)
    }
}

pub struct Light(u32);

impl FromStr for Light {
    type Err = ParseLightError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(s.parse().map(Self)?)
    }
}

pub enum ParseInstructionError {
    NoDash,
    ParseLight(ParseLightError),
}

impl From<ParseLightError> for ParseInstructionError {
    fn from(value: ParseLightError) -> Self {
        Self::ParseLight(value)
    }
}

// This is connected to those.
pub struct Instruction {
    this: Light,
    those: Vec<Light>,
}

impl FromStr for Instruction {
    type Err = ParseInstructionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (this, those) = s.split_once('-').ok_or(ParseInstructionError::NoDash)?;
        let this = this.parse()?;
        let those = those.split(',').map(str::parse).collect::<Result<_, _>>()?;
        Ok(Self { this, those })
    }
}

impl Instruction {
    fn parse(s: &str) -> Option<Self> {
        let (this, those) = s.split_once('-')?;
        let this = (this.parse().ok()?);
        let those = those
            .split(',')
            .map(str::parse)
            .collect::<Result<_, _>>()
            .ok()?;
        Some(Self { this, those })
    }
}

#[must_use]
pub fn solve_part1() -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solve_part1_works() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
    }
}
