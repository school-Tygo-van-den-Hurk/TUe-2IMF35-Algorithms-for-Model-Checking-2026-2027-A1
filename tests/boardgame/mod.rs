use ::tue_2imf35_a1::algo::Algorithm;
use ::tue_2imf35_a1::formulas::Formula;
use ::tue_2imf35_a1::states::StateMachine;

const NUMBER_OF_STATE_MACHINES: usize = 10;

const STATE_MACHINES: [&str; NUMBER_OF_STATE_MACHINES] = [
    include_str!("robots_50.aut"),
    include_str!("robots_100.aut"),
    include_str!("robots_150.aut"),
    include_str!("robots_200.aut"),
    include_str!("robots_250.aut"),
    include_str!("robots_300.aut"),
    include_str!("robots_350.aut"),
    include_str!("robots_400.aut"),
    include_str!("robots_450.aut"),
    include_str!("robots_500.aut"),
];

const NUMBER_OF_FORMULAS: usize = 3;

const FORMULAS: [&str; NUMBER_OF_FORMULAS] = [
    include_str!("exists_winning_play.mcf"),
    include_str!("player2_wins.mcf"),
    include_str!("player2_wins_infinitely_often.mcf"),
];

type OutcomeMap = [[bool; NUMBER_OF_FORMULAS]; NUMBER_OF_STATE_MACHINES];

const OUTCOMES: OutcomeMap = [
    [true, false, false],  // N = 50
    [true, true, true],    // N = 100
    [true, true, true],    // N = 150
    [true, false, false],  // N = 200
    [true, true, true],    // N = 250
    [true, true, true],    // N = 300
    [false, false, false], // N = 350
    [true, true, true],    // N = 400
    [true, true, true],    // N = 450
    [true, false, false],  // N = 500
];

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! test_case {
        ($name:ident, $algorithm:expr, $sm:expr, $f:expr) => {
            #[test]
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
                    "State machine: robots_{}, formula: {}",
                    ($sm + 1) * 50,
                    $f + 1,
                );
            }
        };
        ($name:ident, $algorithm:expr, $sm:expr, $f:expr, ignored) => {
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
                    "State machine: robots_{}, formula: {}",
                    ($sm + 1) * 50,
                    $f + 1,
                );
            }
        };
    }

    // Naive algorithm
    test_case!(naive_robots_50_f1, Algorithm::Naive, 0, 0);
    test_case!(naive_robots_50_f2, Algorithm::Naive, 0, 1);
    test_case!(naive_robots_50_f3, Algorithm::Naive, 0, 2);

    test_case!(naive_robots_100_f1, Algorithm::Naive, 1, 0, ignored);
    test_case!(naive_robots_100_f2, Algorithm::Naive, 1, 1, ignored);
    test_case!(naive_robots_100_f3, Algorithm::Naive, 1, 2, ignored);

    test_case!(naive_robots_150_f1, Algorithm::Naive, 2, 0, ignored);
    test_case!(naive_robots_150_f2, Algorithm::Naive, 2, 1, ignored);
    test_case!(naive_robots_150_f3, Algorithm::Naive, 2, 2, ignored);

    test_case!(naive_robots_200_f1, Algorithm::Naive, 3, 0, ignored);
    test_case!(naive_robots_200_f2, Algorithm::Naive, 3, 1, ignored);
    test_case!(naive_robots_200_f3, Algorithm::Naive, 3, 2, ignored);

    test_case!(naive_robots_250_f1, Algorithm::Naive, 4, 0, ignored);
    test_case!(naive_robots_250_f2, Algorithm::Naive, 4, 1, ignored);
    test_case!(naive_robots_250_f3, Algorithm::Naive, 4, 2, ignored);

    test_case!(naive_robots_300_f1, Algorithm::Naive, 5, 0, ignored);
    test_case!(naive_robots_300_f2, Algorithm::Naive, 5, 1, ignored);
    test_case!(naive_robots_300_f3, Algorithm::Naive, 5, 2, ignored);

    test_case!(naive_robots_350_f1, Algorithm::Naive, 6, 0, ignored);
    test_case!(naive_robots_350_f2, Algorithm::Naive, 6, 1, ignored);
    test_case!(naive_robots_350_f3, Algorithm::Naive, 6, 2, ignored);

    test_case!(naive_robots_400_f1, Algorithm::Naive, 7, 0, ignored);
    test_case!(naive_robots_400_f2, Algorithm::Naive, 7, 1, ignored);
    test_case!(naive_robots_400_f3, Algorithm::Naive, 7, 2, ignored);

    test_case!(naive_robots_450_f1, Algorithm::Naive, 8, 0, ignored);
    test_case!(naive_robots_450_f2, Algorithm::Naive, 8, 1, ignored);
    test_case!(naive_robots_450_f3, Algorithm::Naive, 8, 2, ignored);

    test_case!(naive_robots_500_f1, Algorithm::Naive, 9, 0, ignored);
    test_case!(naive_robots_500_f2, Algorithm::Naive, 9, 1, ignored);
    test_case!(naive_robots_500_f3, Algorithm::Naive, 9, 2, ignored);

    // Emerson-Lei algorithm
    test_case!(emerson_lei_robots_50_f1, Algorithm::EmersonLei, 0, 0);
    test_case!(emerson_lei_robots_50_f2, Algorithm::EmersonLei, 0, 1);
    test_case!(emerson_lei_robots_50_f3, Algorithm::EmersonLei, 0, 2);

    test_case!(emerson_lei_robots_100_f1, Algorithm::EmersonLei, 1, 0, ignored);
    test_case!(emerson_lei_robots_100_f2, Algorithm::EmersonLei, 1, 1, ignored);
    test_case!(emerson_lei_robots_100_f3, Algorithm::EmersonLei, 1, 2, ignored);

    test_case!(emerson_lei_robots_150_f1, Algorithm::EmersonLei, 2, 0, ignored);
    test_case!(emerson_lei_robots_150_f2, Algorithm::EmersonLei, 2, 1, ignored);
    test_case!(emerson_lei_robots_150_f3, Algorithm::EmersonLei, 2, 2, ignored);

    test_case!(emerson_lei_robots_200_f1, Algorithm::EmersonLei, 3, 0, ignored);
    test_case!(emerson_lei_robots_200_f2, Algorithm::EmersonLei, 3, 1, ignored);
    test_case!(emerson_lei_robots_200_f3, Algorithm::EmersonLei, 3, 2, ignored);

    test_case!(emerson_lei_robots_250_f1, Algorithm::EmersonLei, 4, 0, ignored);
    test_case!(emerson_lei_robots_250_f2, Algorithm::EmersonLei, 4, 1, ignored);
    test_case!(emerson_lei_robots_250_f3, Algorithm::EmersonLei, 4, 2, ignored);

    test_case!(emerson_lei_robots_300_f1, Algorithm::EmersonLei, 5, 0, ignored);
    test_case!(emerson_lei_robots_300_f2, Algorithm::EmersonLei, 5, 1, ignored);
    test_case!(emerson_lei_robots_300_f3, Algorithm::EmersonLei, 5, 2, ignored);

    test_case!(emerson_lei_robots_350_f1, Algorithm::EmersonLei, 6, 0, ignored);
    test_case!(emerson_lei_robots_350_f2, Algorithm::EmersonLei, 6, 1, ignored);
    test_case!(emerson_lei_robots_350_f3, Algorithm::EmersonLei, 6, 2, ignored);

    test_case!(emerson_lei_robots_400_f1, Algorithm::EmersonLei, 7, 0, ignored);
    test_case!(emerson_lei_robots_400_f2, Algorithm::EmersonLei, 7, 1, ignored);
    test_case!(emerson_lei_robots_400_f3, Algorithm::EmersonLei, 7, 2, ignored);

    test_case!(emerson_lei_robots_450_f1, Algorithm::EmersonLei, 8, 0, ignored);
    test_case!(emerson_lei_robots_450_f2, Algorithm::EmersonLei, 8, 1, ignored);
    test_case!(emerson_lei_robots_450_f3, Algorithm::EmersonLei, 8, 2, ignored);

    test_case!(emerson_lei_robots_500_f1, Algorithm::EmersonLei, 9, 0, ignored);
    test_case!(emerson_lei_robots_500_f2, Algorithm::EmersonLei, 9, 1, ignored);
    test_case!(emerson_lei_robots_500_f3, Algorithm::EmersonLei, 9, 2, ignored);
}
