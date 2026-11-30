const EXAMPLE_INPUT: &'static str = r##"des (0,12,10)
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
(9,"free(p1, f2)",0)"##;

#[cfg(test)]
mod states_parser_tests {
    use tue_2imf35_a1::states::StateMachine;
    use super::EXAMPLE_INPUT;

    #[test]
    fn test_parser() {
        if let Err(err) = StateMachine::parse(EXAMPLE_INPUT) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }
}
