use std::{collections::BTreeSet as Set, fmt, str};

use crate::day6::{Light, ParseLightError};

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
        let mut those = self.those.iter().copied().map(|Light(that)| that);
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

impl str::FromStr for Instruction {
    type Err = ParseInstructionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (this, those) = s.split_once('-').ok_or(ParseInstructionError::NoDash)?;
        Ok(Self {
            this: this.parse()?,
            those: those.split(',').map(str::parse).collect::<Result<_, _>>()?,
        })
    }
}
