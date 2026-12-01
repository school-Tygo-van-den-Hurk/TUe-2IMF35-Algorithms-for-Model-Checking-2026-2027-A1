use ::std::collections::HashSet;
use ::std::collections::HashMap;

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

#[cfg(test)]
mod tests {
    use tue_2imf35_a1::states::StateMachine;
    use super::*;
        
    #[test]
    fn test_state_machine_new() {
        let initial_state = 0;
        let number_of_states = 10;
        let number_of_transitions = 12;
        match StateMachine::new(DEFINITION) {
            Err(err) => panic!("Parsing had an error: {err:?}"),
            Ok(state_machine) => {
                
                assert_eq!(
                    state_machine.number_of_transitions(),
                    number_of_transitions,
                    "the property 'number_of_transitions' did not match"
                );
                
                assert_eq!(
                    state_machine.number_of_states(),
                    number_of_states,
                    "the property 'number_of_states' did not match"
                );
                
                assert_eq!(
                    state_machine.initial_state(),
                    initial_state,
                    "the property 'initial_state' did not match"
                );

                assert_eq!(
                    state_machine.number_of_transitions(),
                    state_machine.transitions().values().map(|value| value.len()).sum(),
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
                    state_machine.transitions(),
                    &transitions,
                    "transitions do not match",
                )
            }
        }
    }
}
