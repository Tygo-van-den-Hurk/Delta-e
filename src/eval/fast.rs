
use ::std::collections::HashMap;
use ::fixedbitset::FixedBitSet;
use crate::formula::FixedPointIdentifier;
use crate::formula::Formula;
use crate::state_machine::State;
use crate::state_machine::StateMachine;

type Environment<'a> =
    dyn Fn(FixedPointIdentifier) -> Option<&'a FixedBitSet> + 'a;

/// For each action and target state, stores all predecessor states.
struct ModalIndex<'a> {
    predecessors: HashMap<&'a str, Vec<Vec<State>>>,
}

impl<'a> ModalIndex<'a> {
    fn new(state_machine: &StateMachine<'a>) -> Self {
        let number_of_states = state_machine.number_of_states();

        let mut predecessors = HashMap::new();

        for (&source, transitions) in state_machine.transitions() {
            for &(action, target) in transitions {
                let index = predecessors
                    .entry(action)
                    .or_insert_with(|| vec![Vec::new(); number_of_states]);

                index[target].push(source);
            }
        }

        Self { predecessors }
    }

    /// Computes <action>formula.
    ///
    /// Only visits incoming transitions of states in `inner`.
    fn diamond(
        &self,
        action: &str,
        inner: &FixedBitSet,
        number_of_states: usize,
    ) -> FixedBitSet {
        let mut result = FixedBitSet::with_capacity(number_of_states);

        let Some(predecessors) = self.predecessors.get(action) else {
            return result;
        };

        for target in inner.ones() {
            for &source in &predecessors[target] {
                result.insert(source);
            }
        }

        result
    }

    /// Computes [action]formula using:
    ///
    /// [a]X = !<a>!X
    fn square(
        &self,
        action: &str,
        inner: &FixedBitSet,
        all_states: &FixedBitSet,
    ) -> FixedBitSet {
        let mut not_inner = all_states.clone();
        not_inner.difference_with(inner);

        let bad_states = self.diamond(
            action,
            &not_inner,
            all_states.len(),
        );

        let mut result = all_states.clone();
        result.difference_with(&bad_states);

        result
    }
}

fn eval<'a>(
    index: &ModalIndex<'a>,
    all_states: &FixedBitSet,
    formula: &Formula<'a>,
    env: &Environment<'_>,
) -> FixedBitSet {
    let number_of_states = all_states.len();

    match formula {
        Formula::False => {
            FixedBitSet::with_capacity(number_of_states)
        }

        Formula::True => all_states.clone(),

        Formula::FixedPoint { identifier } => {
            env(*identifier)
                .cloned()
                .unwrap_or_else(|| FixedBitSet::with_capacity(number_of_states))
        }

        Formula::And { left, right } => {
            let mut left = eval(index, all_states, left, env);

            // false && X = false
            if left.ones().next().is_none() {
                return left;
            }

            let right = eval(index, all_states, right, env);

            // true && X = X
            if left == *all_states {
                return right;
            }

            left.intersect_with(&right);
            left
        }

        Formula::Or { left, right } => {
            let mut left = eval(index, all_states, left, env);

            // true || X = true
            if left == *all_states {
                return left;
            }

            let right = eval(index, all_states, right, env);

            // false || X = X
            if left.ones().next().is_none() {
                return right;
            }

            left.union_with(&right);
            left
        }

        Formula::Diamond { action, inner } => {
            let inner = eval(index, all_states, inner, env);

            index.diamond(action, &inner, number_of_states)
        }

        Formula::Square { action, inner } => {
            let inner = eval(index, all_states, inner, env);

            index.square(action, &inner, all_states)
        }

        Formula::Mu { identifier, inner } => {
            let mut approximation =
                FixedBitSet::with_capacity(number_of_states);

            loop {
                let scoped_env = |name: FixedPointIdentifier| {
                    if name == *identifier {
                        Some(&approximation)
                    } else {
                        env(name)
                    }
                };

                let next = eval(index, all_states, inner, &scoped_env);

                if next == approximation {
                    return next;
                }

                approximation = next;
            }
        }

        Formula::Nu { identifier, inner } => {
            let mut approximation = all_states.clone();

            loop {
                let scoped_env = |name: FixedPointIdentifier| {
                    if name == *identifier {
                        Some(&approximation)
                    } else {
                        env(name)
                    }
                };

                let next = eval(index, all_states, inner, &scoped_env);

                if next == approximation {
                    return next;
                }

                approximation = next;
            }
        }
    }
}

/// Whether the initial state satisfies the formula.
pub fn satisfies<'a>(
    state_machine: &StateMachine<'a>,
    formula: &Formula<'a>,
) -> bool {
    let number_of_states = state_machine.number_of_states();

    let mut all_states = FixedBitSet::with_capacity(number_of_states);
    all_states.set_range(..number_of_states, true);

    let index = ModalIndex::new(state_machine);

    let environment = |_: FixedPointIdentifier| -> Option<&FixedBitSet> {
        None
    };

    let result = eval(
        &index,
        &all_states,
        formula,
        &environment,
    );

    result.contains(state_machine.initial_state())
}
