use std::collections::HashSet;

use crate::formulas::Formula;
use crate::states::{State, StateMachine};

type Environment<'a> = dyn Fn(&str) -> Option<HashSet<State>> + 'a;

fn eval<'a>(
    state_machine: &StateMachine<'a>,
    formula: &Formula<'a>,
    env: &Environment<'_>,
) -> HashSet<State> {
    let states = state_machine.states();

    match formula {
        Formula::False => HashSet::new(),

        Formula::True => states.clone(),

        Formula::FixedPoint { identifier } => {
            env(identifier).unwrap_or_default()
        }

        Formula::And { left, right } => {
            let left = eval(state_machine, left, env);
            let right = eval(state_machine, right, env);

            left.intersection(&right).copied().collect()
        }

        Formula::Or { left, right } => {
            let left = eval(state_machine, left, env);
            let right = eval(state_machine, right, env);

            left.union(&right).copied().collect()
        }

        Formula::Diamond { action, inner } => {
            let inner = eval(state_machine, inner, env);

            states
                .iter()
                .filter(|&&state| {
                    state_machine
                        .transitions()
                        .get(&state)
                        .is_some_and(|transitions| {
                            transitions.iter().any(|(transition_action, target)| {
                                transition_action == action && inner.contains(target)
                            })
                        })
                })
                .copied()
                .collect()
        }

        Formula::Square { action, inner } => {
            let inner = eval(state_machine, inner, env);

            states
                .iter()
                .filter(|&&state| {
                    state_machine
                        .transitions()
                        .get(&state)
                        .is_none_or(|transitions| {
                            transitions.iter().all(|(transition_action, target)| {
                                transition_action != action || inner.contains(target)
                            })
                        })
                })
                .copied()
                .collect()
        }

        Formula::Mu { identifier, inner } => {
            let mut approximation = HashSet::new();

            loop {
                let scoped_env = |name: &str| {
                    if name == *identifier {
                        Some(approximation.clone())
                    } else {
                        env(name)
                    }
                };

                let next = eval(state_machine, inner, &scoped_env);

                if next == approximation {
                    return next;
                }

                approximation = next;
            }
        }

        Formula::Nu { identifier, inner } => {
            let mut approximation = states.clone();

            loop {
                let scoped_env = |name: &str| {
                    if name == *identifier {
                        Some(approximation.clone())
                    } else {
                        env(name)
                    }
                };

                let next = eval(state_machine, inner, &scoped_env);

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
    let environment = |_: &str| -> Option<HashSet<State>> {
        None
    };

    let result = eval(state_machine, formula, &environment);
    result.contains(&initial_state)
}
