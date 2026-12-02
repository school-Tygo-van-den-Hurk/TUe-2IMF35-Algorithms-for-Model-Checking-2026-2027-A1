use ::fixedbitset::FixedBitSet;

use crate::formulas::Formula;
use crate::states::{State, StateMachine};

type Environment<'a> = dyn Fn(&str) -> Option<&'a FixedBitSet> + 'a;

fn eval<'a>(
    state_machine: &StateMachine<'a>,
    all_states: &FixedBitSet,
    formula: &Formula<'a>,
    env: &Environment<'_>,
) -> FixedBitSet {
    match formula {
        Formula::False => FixedBitSet::with_capacity(all_states.len()),

        Formula::True => all_states.clone(),

        Formula::FixedPoint { identifier } => {
            env(identifier)
                .cloned()
                .unwrap_or_else(|| FixedBitSet::with_capacity(all_states.len()))
        }

        Formula::And { left, right } => {
            let mut left = eval(state_machine, all_states, left, env);
            let right = eval(state_machine, all_states, right, env);

            left.intersect_with(&right);
            left
        }

        Formula::Or { left, right } => {
            let mut left = eval(state_machine, all_states, left, env);
            let right = eval(state_machine, all_states, right, env);

            left.union_with(&right);
            left
        }

        Formula::Diamond { action, inner } => {
            let inner = eval(state_machine, all_states, inner, env);
            let mut result = FixedBitSet::with_capacity(all_states.len());

            for state in all_states.ones() {
                if state_machine
                    .transitions()
                    .get(&state)
                    .is_some_and(|transitions| {
                        transitions.iter().any(|(transition_action, target)| {
                            transition_action == action && inner.contains(*target)
                        })
                    })
                {
                    result.insert(state);
                }
            }

            result
        }

        Formula::Square { action, inner } => {
            let inner = eval(state_machine, all_states, inner, env);
            let mut result = FixedBitSet::with_capacity(all_states.len());

            for state in all_states.ones() {
                if state_machine
                    .transitions()
                    .get(&state)
                    .is_none_or(|transitions| {
                        transitions.iter().all(|(transition_action, target)| {
                            transition_action != action || inner.contains(*target)
                        })
                    })
                {
                    result.insert(state);
                }
            }

            result
        }

        Formula::Mu { identifier, inner } => {
            let mut approximation = FixedBitSet::with_capacity(all_states.len());

            loop {
                let scoped_env = |name: &str| {
                    if name == *identifier {
                        Some(&approximation)
                    } else {
                        env(name)
                    }
                };

                let next = eval(state_machine, all_states, inner, &scoped_env);

                if next == approximation {
                    return next;
                }

                approximation = next;
            }
        }

        Formula::Nu { identifier, inner } => {
            let mut approximation = all_states.clone();

            loop {
                let scoped_env = |name: &str| {
                    if name == *identifier {
                        Some(&approximation)
                    } else {
                        env(name)
                    }
                };

                let next = eval(state_machine, all_states, inner, &scoped_env);

                if next == approximation {
                    return next;
                }

                approximation = next;
            }
        }
    }
}

/// Whether or not this state machine satisfies the formula using the
/// naive algorithm.
pub fn satisfies_naive<'a>(
    state_machine: &StateMachine<'a>,
    formula: &Formula<'a>,
    initial_state: State,
) -> bool {
    let environment = |_: &str| -> Option<&FixedBitSet> { None };
    let number_of_states = state_machine.number_of_states();
    let mut all_states = FixedBitSet::with_capacity(number_of_states);
    all_states.set_range(..number_of_states, true);
    let result = eval(state_machine, &all_states, formula, &environment);
    result.contains(initial_state)
}
