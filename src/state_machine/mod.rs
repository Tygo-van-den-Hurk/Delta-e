//! # State Machines
//! 
//! State machines are label transition systems from the AUT format. You can
//! parse them using the `TryFrom<&str>` trait like so:
//! 
//! ```
//! # use ::delta_e::state_machine::StateMachine;
//! let state_machine = StateMachine::try_from("des (0,0,1)")
//!     .expect("could not parse state machine from aut format");
//! assert_eq!(state_machine, StateMachine::new());
//! ```
//! 

use ::core::result::Result;
use ::std::collections::HashSet;
use ::pest::iterators::Pair;
use ::std::collections::HashMap;

/// A state in the state machine.
pub type State = usize;

/// The collection of edges between states.
pub type Edges<'a> = HashMap<State, HashSet<(&'a str, State)>>;

/// A state machine.
#[derive(::pest_derive::Parser)]
#[grammar = "state_machine/grammar.pest"]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateMachine<'a> {
    states: HashSet<State>,
    number_of_transitions: usize,
    initial_state: State,
    transitions: Edges<'a>
}

impl<'a> StateMachine<'a> {
    
    /// Creates a new StateMachine.
    pub fn new() -> Self {
        let mut states = HashSet::new();
        states.insert(0);
        Self {
            states: states,
            number_of_transitions: 0,
            initial_state: 0,
            transitions: HashMap::new(),
        }
    }

    /// Adds a transition between two states. Adds states if this state did not
    /// already exist.
    pub fn add_transition(
        &mut self,
        starting_state: State,
        label: &'a str,
        end_state: State,
    ) {
        let max = ::std::cmp::max(starting_state, end_state);
        if !self.states.contains(&max) {
            self.states = (0..=max).collect();
        }

        let new = self.transitions
            .entry(starting_state)
            .or_default()
            .insert((label, end_state));

        if new {
            self.number_of_transitions += 1;
        }
    }

    /// The number of states this state machine has.
    pub fn number_of_states(&self) -> usize {
        self.states.len()
    }

    /// The number of transitions this state machine has.
    pub fn number_of_transitions(&self) -> usize {
        self.number_of_transitions
    }

    /// The initial state of this state machine.
    pub fn initial_state(&self) -> usize {
        self.initial_state
    }

    /// Returns the transitions in the state machine.
    pub fn transitions(&self) -> &Edges<'a> {
        &self.transitions
    }

    /// Returns all the states in the state machine.
    pub fn states(&self) -> &HashSet<State> {
        &self.states
    }
}

fn add_transition<'a>(
    transitions: &mut Edges<'a>,
    transition: Pair<'a, Rule>,
) {
    let inner = transition.into_inner();

    let start_state = inner
        .find_first_tagged("start_state")
        .expect("no `start_state` tag found")
        .as_str()
        .parse::<State>()
        .expect("could not parse `start_state`");

    let label = inner
        .find_first_tagged("label")
        .expect("no `label` tag found")
        .as_str();

    let end_state = inner
        .find_first_tagged("end_state")
        .expect("no `end_state` tag found")
        .as_str()
        .parse::<State>()
        .expect("could not parse `end_state`");

    transitions.entry(start_state)
        .or_default()
        .insert((label, end_state));
}

impl<'a> TryFrom<&'a str> for StateMachine<'a> {
    type Error = ::pest::error::Error<Rule>;

    fn try_from(input: &'a str) -> Result<Self, Self::Error> {
        let parsed = <Self as ::pest::Parser<Rule>>::parse(
            Rule::Main,
            input,
        )?;

        let main = parsed.into_iter().next().expect("no pair in main");
        let mut inner = main.into_inner();
        let aut_header = inner.next().unwrap();
        let header = aut_header.into_inner();
        
        // Safe to unwrap because pest parsed it.
        let initial_state = header
            .find_first_tagged("initial_state")
            .expect("no `initial_state` tag found")
            .as_str()
            .parse::<State>()
            .expect("could not parse initial state as state");

        let number_of_transitions = header
            .find_first_tagged("number_of_transitions")
            .expect("no `number_of_transitions` tag found")
            .as_str()
            .parse::<usize>()
            .expect("could not parse number of transitions as number");

        let number_of_states = header
            .find_first_tagged("number_of_states")
            .expect("no `number_of_states` tag found")
            .as_str()
            .parse::<usize>()
            .expect("could not parse number of states as number");
        
        let mut transitions = HashMap::new();
        for transition in inner {
            match transition.as_rule().clone() {
                Rule::EOI => break,
                Rule::AutEdge => add_transition(&mut transitions, transition),
                _ => unreachable!("Should not happen by definition of parser"),
            }
        }

        let states = (0..number_of_states).collect();
        Ok(Self {
            states,
            number_of_transitions,
            initial_state,
            transitions
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_try_from_string_simple() {
        let definition = "des (0,0,1)\n";
        let state_machine = StateMachine::try_from(definition)
            .expect("could not parse state machine from definition");
        assert_eq!(state_machine, StateMachine {
            initial_state: 0,
            number_of_transitions: 0,
            transitions: HashMap::new(),
            states: HashSet::from([0]),
        });
    }
}
