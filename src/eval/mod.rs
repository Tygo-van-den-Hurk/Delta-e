//! # Formula Evaluation
//! 
//! Evaluators for whether a `StateMachine` satisfies a given `Formula`.
//! 

use crate::state_machine::StateMachine;
use crate::formula::Formula;

use ::std::fmt::Display;
use ::std::fmt::Result as FmtResult;
use ::std::fmt::Formatter;
use std::str::FromStr;

pub mod naive;
pub mod fast;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Algorithm {
    /// The naive algorithm, almost always the slowest.
    Naive,

    /// The fastest algorithm I have developed.
    #[default]
    Fast,
}

pub fn satisfies(
    state_machine: &StateMachine,
    formula: &Formula,
    algorithm: &Algorithm,
) -> bool {
    match algorithm {
        Algorithm::Fast => fast::satisfies(state_machine, formula),
        Algorithm::Naive => naive::satisfies(state_machine, formula),
    }
}

impl Display for Algorithm {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        write!(formatter, "{}", match self {
            Algorithm::Naive => "naive",
            Algorithm::Fast => "fast",
        })
    }
}

impl FromStr for Algorithm {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input {
            "naive" => Ok(Algorithm::Naive),
            "fast" => Ok(Algorithm::Fast),
            otherwise => Err(format!(
                "not an available algorithm: '{otherwise}'"
            )),
        }
    }
}
