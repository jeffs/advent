//! <https://adventofcode.com/2026/day/6>

#![expect(unused, reason = "wip")]

use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fmt, mem,
    num::ParseIntError,
    str::FromStr,
};

#[derive(Debug)]
pub enum ParseLightError {
    ParseInt(ParseIntError),
}

impl From<ParseIntError> for ParseLightError {
    fn from(value: ParseIntError) -> Self {
        Self::ParseInt(value)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Light(u32);

impl FromStr for Light {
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

#[derive(Debug)]
pub enum ParseInstructionError {
    NoDash,
    ParseLight(ParseLightError),
}

impl From<ParseLightError> for ParseInstructionError {
    fn from(value: ParseLightError) -> Self {
        Self::ParseLight(value)
    }
}

struct InstructionDebugView<'a> {
    this: Light,
    those: &'a Set<Light>,
}

impl fmt::Debug for InstructionDebugView<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Light(this) = self.this;
        let mut those = self.those.iter().map(|Light(that)| that);
        match those.next() {
            None => write!(f, "{this}-"),
            Some(that) => {
                write!(f, "{this}-{that}")?;
                those.try_for_each(|that| write!(f, ",{that:?}"))
            }
        }
    }
}

// This is connected to those.
pub struct Instruction {
    this: Light,
    those: Set<Light>,
}

impl FromStr for Instruction {
    type Err = ParseInstructionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (this, those) = s.split_once('-').ok_or(ParseInstructionError::NoDash)?;
        Ok(Self {
            this: this.parse()?,
            those: those.split(',').map(str::parse).collect::<Result<_, _>>()?,
        })
    }
}

#[derive(Debug)]
pub enum ParseInstructionManualError {
    /// An instruction could not be parsed.
    ParseInstruction(ParseInstructionError),
    /// Multiple instructions were found for the light.
    Duplicate(Light),
}

impl From<ParseInstructionError> for ParseInstructionManualError {
    fn from(value: ParseInstructionError) -> Self {
        Self::ParseInstruction(value)
    }
}

type ConnectionMap = Map<Light, Set<Light>>;

/// Returns all the `old` connections as well as their reverses.
///
/// This effectively converts a directed graph to an undirected one.
fn disorient(old: &ConnectionMap) -> ConnectionMap {
    let mut new = old.clone();
    for (this, those) in old {
        for that in those {
            new.entry(*that).or_default().insert(*this);
        }
    }
    new
}

/// An undirected graph where nodes are lights, and edges are connections.
#[derive(PartialEq, Eq)]
pub struct InstructionManual {
    /// Maps each light to its connections.
    connections: ConnectionMap,
}

impl FromStr for InstructionManual {
    type Err = ParseInstructionManualError;

    /// Parses puzzle input.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let connections = s.lines().try_fold(ConnectionMap::new(), |mut map, line| {
            let Instruction { this, those } = line.parse()?;
            match map.insert(this, those) {
                None => Ok(map),
                Some(_) => Err(ParseInstructionManualError::Duplicate(this)),
            }
        })?;
        Ok(Self {
            // The puzzle input is directed, but connections are conceptually undirected.
            connections: disorient(&connections),
        })
    }
}

impl fmt::Debug for InstructionManual {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let instructions = self
            .connections
            .iter()
            .map(|(&this, those)| InstructionDebugView { this, those });
        f.debug_list().entries(instructions).finish()
    }
}

impl fmt::Display for InstructionManual {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.connections.iter().try_for_each(|(&this, those)| {
            fmt::Debug::fmt(&InstructionDebugView { this, those }, f)?;
            writeln!(f)
        })
    }
}

#[must_use]
pub fn solve_part1(manual: &InstructionManual) -> Light {
    // While there's more than one light in the grid:
    //   Find a corner.
    //   Choose one of its borders.
    //   Four times:
    //     Walk the border until we hit another corner.
    //     Walk the other corner's other border until we hit another corner.
    //   Remove the walked lights (corners and borders) from the graph.
    // The remaining light (if any) is the center of the grid.
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    fn map(connections: &[(u32, &[u32])]) -> InstructionManual {
        InstructionManual {
            connections: connections
                .iter()
                .map(|&(this, those)| (Light(this), those.iter().copied().map(Light).collect()))
                .collect(),
        }
    }

    #[test]
    fn parse_part1_works() {
        // 4--9--2
        // |  |  |
        // 1--6--5
        // |  |  |
        // 3--8--7
        let want = map(&[
            (4, &[9, 1]),
            (9, &[2, 6, 4]),
            (2, &[5, 9]),
            (1, &[4, 6, 3]),
            (6, &[9, 5, 8, 1]),
            (5, &[2, 7, 6]),
            (3, &[1, 8]),
            (8, &[6, 7, 3]),
            (7, &[5, 8]),
        ]);
        let got = INPUT.parse::<InstructionManual>().unwrap();
        assert_eq!(got, want, "{got}");
    }

    #[test]
    fn solve_part1_works() {
        let manual = INPUT.parse().unwrap();
        assert_eq!(solve_part1(&manual), Light(6));
    }
}
