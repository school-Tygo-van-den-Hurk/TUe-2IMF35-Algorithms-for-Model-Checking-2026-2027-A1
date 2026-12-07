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
    pub fn parse<'input>(
        input: &'input str
    ) -> Result<Pairs<'input, Rule>, Error<Rule>> {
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
    type Error = Error<Rule>;

    fn try_from(input: &'a str) -> Result<Self, Self::Error> {
        let parsed = Self::parse(input)?;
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
            .unwrap();

        let number_of_transitions = header
            .find_first_tagged("number_of_transitions")
            .expect("no `number_of_transitions` tag found")
            .as_str()
            .parse::<usize>()
            .unwrap();

        let number_of_states = header
            .find_first_tagged("number_of_states")
            .expect("no `number_of_states` tag found")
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
