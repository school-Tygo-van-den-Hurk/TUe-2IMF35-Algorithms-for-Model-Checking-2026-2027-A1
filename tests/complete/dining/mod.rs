use ::tue_2imf35_a1::algo::Algorithm;
use ::tue_2imf35_a1::formulas::Formula;
use ::tue_2imf35_a1::states::StateMachine;

const NUMBER_OF_STATE_MACHINES: usize = 10;

const STATE_MACHINES: [&str;NUMBER_OF_STATE_MACHINES] = [
    include_str!("dining_1.aut"),
    include_str!("dining_2.aut"),
    include_str!("dining_3.aut"),
    include_str!("dining_4.aut"),
    include_str!("dining_5.aut"),
    include_str!("dining_6.aut"),
    include_str!("dining_7.aut"),
    include_str!("dining_8.aut"),
    include_str!("dining_9.aut"),
    include_str!("dining_10.aut"),
];

const NUMBER_OF_FORMULAS: usize = 4;

const FORMULAS: [&str; NUMBER_OF_FORMULAS] = [
    include_str!("invariantly_inevitably_eat.mcf"),
    include_str!("invariantly_plato_starves.mcf"),
    include_str!("invariantly_possibly_eat.mcf"),
    include_str!("plato_infinitely_often_can_eat.mcf"),
];

type OutcomeMap = [[bool; NUMBER_OF_FORMULAS]; NUMBER_OF_STATE_MACHINES];

const OUTCOMES: OutcomeMap = [
    [false, false, false, true],
    [false, false, false, true],
    [false, false, false, true],
    [false, false, false, true],
    [false, false, false, true],
    [false, false, false, true],
    [false, false, false, true],
    [false, false, false, true],
    [false, false, false, true],
    [false, false, false, true],
];

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! test_case {
        ($name:ident, $algorithm:expr, $sm:expr, $f:expr) => {
            
            #[test]
            #[ignore = "Long-running test"]
            fn $name() {
                let state_machine = StateMachine::new(STATE_MACHINES[$sm]).unwrap();
                let formula = Formula::new(FORMULAS[$f]).unwrap();

                assert_eq!(
                    state_machine
                        .eval()
                        .algorithm($algorithm)
                        .formula(formula)
                        .check(),
                    OUTCOMES[$sm][$f],
                    "State machine: {}, formula: {}",
                    $sm + 1,
                    $f + 1,
                );
            }
        };
    }

    // Naive algorithm
    test_case!(naive_dining_1_f1, Algorithm::Naive, 0, 0);
    test_case!(naive_dining_1_f2, Algorithm::Naive, 0, 1);
    test_case!(naive_dining_1_f3, Algorithm::Naive, 0, 2);
    test_case!(naive_dining_1_f4, Algorithm::Naive, 0, 3);

    test_case!(naive_dining_2_f1, Algorithm::Naive, 1, 0);
    test_case!(naive_dining_2_f2, Algorithm::Naive, 1, 1);
    test_case!(naive_dining_2_f3, Algorithm::Naive, 1, 2);
    test_case!(naive_dining_2_f4, Algorithm::Naive, 1, 3);

    test_case!(naive_dining_3_f1, Algorithm::Naive, 2, 0);
    test_case!(naive_dining_3_f2, Algorithm::Naive, 2, 1);
    test_case!(naive_dining_3_f3, Algorithm::Naive, 2, 2);
    test_case!(naive_dining_3_f4, Algorithm::Naive, 2, 3);

    test_case!(naive_dining_4_f1, Algorithm::Naive, 3, 0);
    test_case!(naive_dining_4_f2, Algorithm::Naive, 3, 1);
    test_case!(naive_dining_4_f3, Algorithm::Naive, 3, 2);
    test_case!(naive_dining_4_f4, Algorithm::Naive, 3, 3);

    test_case!(naive_dining_5_f1, Algorithm::Naive, 4, 0);
    test_case!(naive_dining_5_f2, Algorithm::Naive, 4, 1);
    test_case!(naive_dining_5_f3, Algorithm::Naive, 4, 2);
    test_case!(naive_dining_5_f4, Algorithm::Naive, 4, 3);

    test_case!(naive_dining_6_f1, Algorithm::Naive, 5, 0);
    test_case!(naive_dining_6_f2, Algorithm::Naive, 5, 1);
    test_case!(naive_dining_6_f3, Algorithm::Naive, 5, 2);
    test_case!(naive_dining_6_f4, Algorithm::Naive, 5, 3);

    test_case!(naive_dining_7_f1, Algorithm::Naive, 6, 0);
    test_case!(naive_dining_7_f2, Algorithm::Naive, 6, 1);
    test_case!(naive_dining_7_f3, Algorithm::Naive, 6, 2);
    test_case!(naive_dining_7_f4, Algorithm::Naive, 6, 3);

    test_case!(naive_dining_8_f1, Algorithm::Naive, 7, 0);
    test_case!(naive_dining_8_f2, Algorithm::Naive, 7, 1);
    test_case!(naive_dining_8_f3, Algorithm::Naive, 7, 2);
    test_case!(naive_dining_8_f4, Algorithm::Naive, 7, 3);

    test_case!(naive_dining_9_f1, Algorithm::Naive, 8, 0);
    test_case!(naive_dining_9_f2, Algorithm::Naive, 8, 1);
    test_case!(naive_dining_9_f3, Algorithm::Naive, 8, 2);
    test_case!(naive_dining_9_f4, Algorithm::Naive, 8, 3);

    test_case!(naive_dining_10_f1, Algorithm::Naive, 9, 0);
    test_case!(naive_dining_10_f2, Algorithm::Naive, 9, 1);
    test_case!(naive_dining_10_f3, Algorithm::Naive, 9, 2);
    test_case!(naive_dining_10_f4, Algorithm::Naive, 9, 3);

    // Emerson-Lei algorithm
    test_case!(emerson_lei_dining_1_f1, Algorithm::EmersonLei, 0, 0);
    test_case!(emerson_lei_dining_1_f2, Algorithm::EmersonLei, 0, 1);
    test_case!(emerson_lei_dining_1_f3, Algorithm::EmersonLei, 0, 2);
    test_case!(emerson_lei_dining_1_f4, Algorithm::EmersonLei, 0, 3);

    test_case!(emerson_lei_dining_2_f1, Algorithm::EmersonLei, 1, 0);
    test_case!(emerson_lei_dining_2_f2, Algorithm::EmersonLei, 1, 1);
    test_case!(emerson_lei_dining_2_f3, Algorithm::EmersonLei, 1, 2);
    test_case!(emerson_lei_dining_2_f4, Algorithm::EmersonLei, 1, 3);

    test_case!(emerson_lei_dining_3_f1, Algorithm::EmersonLei, 2, 0);
    test_case!(emerson_lei_dining_3_f2, Algorithm::EmersonLei, 2, 1);
    test_case!(emerson_lei_dining_3_f3, Algorithm::EmersonLei, 2, 2);
    test_case!(emerson_lei_dining_3_f4, Algorithm::EmersonLei, 2, 3);

    test_case!(emerson_lei_dining_4_f1, Algorithm::EmersonLei, 3, 0);
    test_case!(emerson_lei_dining_4_f2, Algorithm::EmersonLei, 3, 1);
    test_case!(emerson_lei_dining_4_f3, Algorithm::EmersonLei, 3, 2);
    test_case!(emerson_lei_dining_4_f4, Algorithm::EmersonLei, 3, 3);

    test_case!(emerson_lei_dining_5_f1, Algorithm::EmersonLei, 4, 0);
    test_case!(emerson_lei_dining_5_f2, Algorithm::EmersonLei, 4, 1);
    test_case!(emerson_lei_dining_5_f3, Algorithm::EmersonLei, 4, 2);
    test_case!(emerson_lei_dining_5_f4, Algorithm::EmersonLei, 4, 3);

    test_case!(emerson_lei_dining_6_f1, Algorithm::EmersonLei, 5, 0);
    test_case!(emerson_lei_dining_6_f2, Algorithm::EmersonLei, 5, 1);
    test_case!(emerson_lei_dining_6_f3, Algorithm::EmersonLei, 5, 2);
    test_case!(emerson_lei_dining_6_f4, Algorithm::EmersonLei, 5, 3);

    test_case!(emerson_lei_dining_7_f1, Algorithm::EmersonLei, 6, 0);
    test_case!(emerson_lei_dining_7_f2, Algorithm::EmersonLei, 6, 1);
    test_case!(emerson_lei_dining_7_f3, Algorithm::EmersonLei, 6, 2);
    test_case!(emerson_lei_dining_7_f4, Algorithm::EmersonLei, 6, 3);

    test_case!(emerson_lei_dining_8_f1, Algorithm::EmersonLei, 7, 0);
    test_case!(emerson_lei_dining_8_f2, Algorithm::EmersonLei, 7, 1);
    test_case!(emerson_lei_dining_8_f3, Algorithm::EmersonLei, 7, 2);
    test_case!(emerson_lei_dining_8_f4, Algorithm::EmersonLei, 7, 3);

    test_case!(emerson_lei_dining_9_f1, Algorithm::EmersonLei, 8, 0);
    test_case!(emerson_lei_dining_9_f2, Algorithm::EmersonLei, 8, 1);
    test_case!(emerson_lei_dining_9_f3, Algorithm::EmersonLei, 8, 2);
    test_case!(emerson_lei_dining_9_f4, Algorithm::EmersonLei, 8, 3);

    test_case!(emerson_lei_dining_10_f1, Algorithm::EmersonLei, 9, 0);
    test_case!(emerson_lei_dining_10_f2, Algorithm::EmersonLei, 9, 1);
    test_case!(emerson_lei_dining_10_f3, Algorithm::EmersonLei, 9, 2);
    test_case!(emerson_lei_dining_10_f4, Algorithm::EmersonLei, 9, 3);
}
