use crate::algo::Algorithm;
use crate::eval::emersonlei::satisfies_emerson_lei;
use crate::eval::naive::satisfies_naive;
use crate::formulas::Formula;
use crate::states::State;
use crate::states::StateMachine;

pub mod emersonlei;
pub mod naive;

/// Builder pattern for evaluating.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormulaEvaluator<'a> {
    state_machine: &'a StateMachine<'a>,
    algorithm: Algorithm,
    formula: Formula<'a>,
    state: State,
}

impl<'a> FormulaEvaluator<'a> {
    pub fn new(state_machine: &'a StateMachine<'a>) -> Self {
        FormulaEvaluator {
            state: state_machine.initial_state(),
            algorithm: Algorithm::default(),
            state_machine,
            formula: Formula::True,
        }
    }

    /// What algorithm to use to check if the `Formula` is satisfiable.
    pub fn algorithm(mut self, algorithm: Algorithm) -> Self {
        self.algorithm = algorithm;
        self
    }

    /// What `Formula` to check is satisfiable.
    pub fn formula(mut self, formula: Formula<'a>) -> Self {
        self.formula = formula;
        self
    }

    /// From what initial state to check from.
    pub fn from(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    /// Check whether the `StateMachine` from a specific `State` satisfies
    /// the `Formula`.
    pub fn check(self) -> bool {
        match self.algorithm {
            Algorithm::EmersonLei => {
                satisfies_emerson_lei(self.state_machine, &self.formula, self.state)
            }
            Algorithm::Naive => satisfies_naive(
                self.state_machine,
                &self.formula,
                self.state_machine.initial_state(),
            ),
        }
    }
}

impl<'a> StateMachine<'a> {
    pub fn eval(&'a self) -> FormulaEvaluator<'a> {
        FormulaEvaluator::new(self)
    }
}
