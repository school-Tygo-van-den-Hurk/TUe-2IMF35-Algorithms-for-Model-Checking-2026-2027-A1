use ::core::result::Result;
use ::std::collections::HashSet;
use ::std::hash::Hash;
use ::pest::error::Error;
use ::pest::iterators::Pair;
use ::pest::iterators::Pairs;
use ::std::collections::HashMap;

/// A state in the state machine.
pub type State = usize;

/// The collection of edges between states.
pub type Edges<'a> = HashMap<State, HashSet<(&'a str, State)>>;

/// A state machine.
#[derive(::pest_derive::Parser)]
#[grammar = "states.pest"]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateMachine<'a> {
    states: HashSet<State>,
    number_of_transitions: usize,
    initial_state: State,
    transitions: Edges<'a>
}

impl<'a> StateMachine<'a> {
    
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

    /// Parse a string into a state space.
    #[allow(unused, dead_code)]
    pub fn parse<'input>(input: &'input str) -> Result<Pairs<'input, Rule>, Error<Rule>> {
        <Self as ::pest::Parser<Rule>>::parse(Rule::main, input)
    }

    /// Creates a new state machine from a string.
    pub fn new(input: &'a str) -> Result<Self, Error<Rule>> {
        Self::try_from(input)
    }
}

fn add_transition<'a>(
    transitions: &mut Edges<'a>,
    transition: Pair<'a, Rule>,
) {
    let mut inner = transition.into_inner();

    let from = inner.next().unwrap().as_str().parse::<State>().unwrap();
    let label = inner.next().unwrap().as_str().trim_matches('"');
    let to = inner.next().unwrap().as_str().parse::<State>().unwrap();

    transitions.entry(from)
        .or_default()
        .insert((label, to));
}

impl<'a> TryFrom<&'a str> for StateMachine<'a> {
    type Error = Error<Rule>;

    fn try_from(input: &'a str) -> Result<Self, Self::Error> {
        let parsed = Self::parse(input)?;
        let main = parsed.into_iter().next().expect("no pair in main");
        let mut inner = main.into_inner();
        let aut_header = inner.next().unwrap();
        let mut header = aut_header.into_inner();
        
        // Safe to unwrap because pest parsed it.
        let initial_state = header.next()
            .unwrap()
            .as_str()
            .parse::<usize>()
            .unwrap();

        let number_of_transitions = header.next()
            .unwrap()
            .as_str()
            .parse::<usize>()
            .unwrap();

        let number_of_states = header.next()
            .unwrap()
            .as_str()
            .parse::<usize>()
            .unwrap();
        
        let mut transitions = HashMap::new();
        for transition in inner {
            match transition.as_rule().clone() {
                Rule::EOI => break,
                Rule::aut_edge => add_transition(&mut transitions, transition),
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

    const DEFINITION: &'static str = r##"des (0,12,10)
(0,"lock(p2, f2)",1)
(0,"lock(p1, f1)",2)
(1,"lock(p1, f1)",3)
(1,"lock(p2, f1)",4)
(2,"lock(p2, f2)",3)
(2,"lock(p1, f2)",5)
(4,"eat(p2)",6)
(5,"eat(p1)",7)
(6,"free(p2, f2)",8)
(7,"free(p1, f1)",9)
(8,"free(p2, f1)",0)
(9,"free(p1, f2)",0)
"##;

    #[test]
    fn test_state_machine_new() {
        let initial_state = 0;
        let number_of_states = 10;
        let number_of_transitions = 12;
        match StateMachine::new(DEFINITION) {
            Err(err) => panic!("Parsing had an error: {err:?}"),
            Ok(state_machine) => {
                
                assert_eq!(
                    state_machine.number_of_transitions,
                    number_of_transitions,
                    "the property 'number_of_transitions' did not match"
                );
                
                assert_eq!(
                    state_machine.number_of_states(),
                    number_of_states,
                    "the property 'number_of_states' did not match"
                );
                
                assert_eq!(
                    state_machine.initial_state,
                    initial_state,
                    "the property 'initial_state' did not match"
                );

                assert_eq!(
                    state_machine.number_of_transitions,
                    state_machine.transitions.values().map(|value| value.len()).sum(),
                    "the property 'number_of_transitions' did not match size of 'transitions'"
                );

                let transitions = HashMap::from([
                    (0, HashSet::from([ 
                        ("lock(p2, f2)", 1),
                        ("lock(p1, f1)", 2)
                    ])),
                    (1, HashSet::from([ 
                        ("lock(p1, f1)", 3),
                        ("lock(p2, f1)", 4),
                    ])),
                    (2, HashSet::from([ 
                        ("lock(p2, f2)", 3),
                        ("lock(p1, f2)", 5),
                    ])),
                    (4, HashSet::from([ ("eat(p2)",6) ])),
                    (5, HashSet::from([ ("eat(p1)",7) ])),
                    (6, HashSet::from([ ("free(p2, f2)",8) ])),
                    (7, HashSet::from([ ("free(p1, f1)",9) ])),
                    (8, HashSet::from([ ("free(p2, f1)",0) ])),
                    (9, HashSet::from([ ("free(p1, f2)",0) ])),
                ]);
                
                assert_eq!(
                    state_machine.transitions,
                    transitions,
                    "transitions do not match",
                )
            }
        }
    }
}
