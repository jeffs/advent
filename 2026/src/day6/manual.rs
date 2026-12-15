use std::{fmt, str};

use crate::day6::{Light, graph::Graph, instruction::ParseInstructionError};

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

/// An undirected graph where nodes are lights, and edges are connections.
#[derive(PartialEq, Eq)]
pub struct InstructionManual {
    /// Maps each light to its connections.
    grid: Graph<Light>,
}

impl str::FromStr for InstructionManual {
    type Err = ParseInstructionManualError;

    /// Parses puzzle input.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self { grid: todo!() })
    }
}

impl fmt::Debug for InstructionManual {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // let instructions = self
        //     .connections
        //     .iter()
        //     .map(|(&this, those)| InstructionDebugView { this, those });
        // f.debug_list().entries(instructions).finish()
        todo!()
    }
}

impl fmt::Display for InstructionManual {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // self.connections.iter().try_for_each(|(&this, those)| {
        //     fmt::Debug::fmt(&InstructionDebugView { this, those }, f)?;
        //     writeln!(f)
        // })
        todo!()
    }
}
