//! # Formula Evaluation
//! 
//! Evaluators for whether a `StateMachine` satisfies a given `Formula`.
//! 

use crate::state_machine::StateMachine;
use crate::formula::Formula;

pub mod naive;
pub mod fast;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Algorithm {
    /// The naive algorithm, almost always the slowest.
    Naive,

    /// The fastest algorithm I have developed.
    Fast,

    /// Choose based on size hints.
    #[default]
    Default,
}

pub fn satisfies(
    state_machine: &StateMachine,
    formula: &Formula,
    algorithm: &Algorithm,
) -> bool {
    match algorithm {
        Algorithm::Fast => fast::satisfies(state_machine, formula),
        Algorithm::Naive => naive::satisfies(state_machine, formula),
        Algorithm::Default => todo!("no default chosen"),
    }
}
