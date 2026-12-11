//! Model checking algorithms for the modal mu-calculus.

use crate::formulas::Formula;
use crate::states::{State, StateMachine};
use ::std::collections::HashMap;

/// Explicit representation of a set of states (indexed by state ID `0..number_of_states`).
pub type StateSet = Vec<bool>;

/// Result of model checking a formula on a state machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckResult {
    /// States in `0..number_of_states` that satisfy the formula.
    pub satisfying_states: StateSet,
    /// Whether the initial state satisfies the formula.
    pub initial_state_satisfies: bool,
    /// Total number of fixed-point iterations performed.
    pub iterations: usize,
}

/// Environment mapping fixed-point variables (e.g. `"X"`) to their current state sets.
type Env<'a> = HashMap<&'a str, StateSet>;

/// Improved model checking algorithm by Emerson and Lei.
pub fn check_emerson_lei<'a>(lts: &StateMachine<'a>, formula: &Formula<'a>) -> CheckResult {
    let mut env: Env<'a> = HashMap::new();
    let mut iterations: usize = 0;

    init_env(formula, lts.number_of_states(), &mut env);

    let satisfying_states = eval_el(lts, formula, &mut env, None, &mut iterations);
    let initial_state_satisfies = satisfying_states
        .get(lts.initial_state())
        .copied()
        .unwrap_or_default();

    CheckResult {
        satisfying_states,
        initial_state_satisfies,
        iterations,
    }
}

fn eval_el<'a>(
    lts: &StateMachine<'a>,
    formula: &Formula<'a>,
    env: &mut Env<'a>,
    enclosing_is_nu: Option<bool>,
    iterations: &mut usize,
) -> StateSet {
    match formula {
        Formula::FixedPoint { identifier } => env.get(identifier).cloned().unwrap_or_default(),
        Formula::True => vec![true; lts.number_of_states()],
        Formula::False => vec![false; lts.number_of_states()],
        Formula::And { left, right } => {
            let l = eval_el(lts, left, env, enclosing_is_nu, iterations);
            let r = eval_el(lts, right, env, enclosing_is_nu, iterations);
            l.iter().zip(r.iter()).map(|(l, r)| *l && *r).collect()
        }
        Formula::Or { left, right } => {
            let l = eval_el(lts, left, env, enclosing_is_nu, iterations);
            let r = eval_el(lts, right, env, enclosing_is_nu, iterations);
            l.iter().zip(r.iter()).map(|(l, r)| *l || *r).collect()
        }
        Formula::Diamond { action, inner } => {
            let inner_eval = eval_el(lts, inner, env, enclosing_is_nu, iterations);
            let n = lts.number_of_states();
            let mut result = vec![false; n];
            for s in 0..n {
                if let Some(transitions) = lts.transitions().get(&s) {
                    for &(transition_action, t) in transitions {
                        if transition_action == *action
                            && inner_eval.get(t).copied().unwrap_or_default()
                        {
                            if let Some(slot) = result.get_mut(s) {
                                *slot = true;
                            }
                            break;
                        }
                    }
                }
            }
            result
        }
        Formula::Square { action, inner } => {
            let inner_eval = eval_el(lts, inner, env, enclosing_is_nu, iterations);
            let n = lts.number_of_states();
            let mut result = vec![true; n];
            for s in 0..n {
                if let Some(transitions) = lts.transitions().get(&s) {
                    for &(transition_action, t) in transitions {
                        if transition_action == *action
                            && !inner_eval.get(t).copied().unwrap_or_default()
                        {
                            if let Some(slot) = result.get_mut(s) {
                                *slot = false;
                            }
                            break;
                        }
                    }
                }
            }
            result
        }
        Formula::Mu { identifier, inner } => {
            if enclosing_is_nu == Some(true) {
                env.insert(identifier, vec![false; lts.number_of_states()]);
            }
            loop {
                *iterations += 1;
                let next = eval_el(lts, inner, env, Some(false), iterations);
                if env.get(identifier).is_some_and(|prev| next == *prev) {
                    break;
                }
                env.insert(identifier, next);
            }
            env.get(identifier).cloned().unwrap_or_default()
        }
        Formula::Nu { identifier, inner } => {
            if enclosing_is_nu == Some(false) {
                env.insert(identifier, vec![true; lts.number_of_states()]);
            }
            loop {
                *iterations += 1;
                let next = eval_el(lts, inner, env, Some(true), iterations);
                if env.get(identifier).is_some_and(|prev| next == *prev) {
                    break;
                }
                env.insert(identifier, next);
            }
            env.get(identifier).cloned().unwrap_or_default()
        }
    }
}

fn init_env<'a>(f: &Formula<'a>, n: usize, env: &mut Env<'a>) {
    match f {
        Formula::Mu { identifier, inner } => {
            env.insert(identifier, vec![false; n]);
            init_env(inner, n, env);
        }
        Formula::Nu { identifier, inner } => {
            env.insert(identifier, vec![true; n]);
            init_env(inner, n, env);
        }
        Formula::Diamond { inner, .. } | Formula::Square { inner, .. } => {
            init_env(inner, n, env);
        }
        Formula::And { left, right } | Formula::Or { left, right } => {
            init_env(left, n, env);
            init_env(right, n, env);
        }
        Formula::True | Formula::False | Formula::FixedPoint { .. } => {}
    }
}

/// Emerson-Lei algorithm.
pub fn satisfies_emerson_lei<'a>(
    state_machine: &StateMachine<'a>,
    formula: &Formula<'a>,
    initial_state: State,
) -> bool {
    let result = check_emerson_lei(state_machine, formula);
    result
        .satisfying_states
        .get(initial_state)
        .copied()
        .unwrap_or_default()
}
