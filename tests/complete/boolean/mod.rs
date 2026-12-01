use tue_2imf35_a1::algo::Algorithm;
use tue_2imf35_a1::formulas::Formula;
use tue_2imf35_a1::states::StateMachine;

#[cfg(test)]
mod tests {
    use super::*;

    fn test(algorithm: Algorithm) {
        let input = include_str!("test.aut");
        let state_machine = StateMachine::new(input).unwrap();
        let formulas: Vec<(Formula<'static>, bool)> = [
            (include_str!("form1.mcf"), false),
            (include_str!("form2.mcf"), true),
            (include_str!("form3.mcf"), false),
            (include_str!("form4.mcf"), false),
            (include_str!("form5.mcf"), true),
            (include_str!("form6.mcf"), true),
            (include_str!("form7.mcf"), false),
            (include_str!("form8.mcf"), true),
            (include_str!("form9.mcf"), true),
        ].iter()
            .map(|(string, result)| (Formula::new(string).unwrap(), *result))
            .collect();

        for (index, (formula, result)) in formulas.into_iter().enumerate() {
            assert_eq!(
                state_machine.eval()
                    .algorithm(algorithm.clone())
                    .formula(formula.clone())
                    .check(),
                result,
                "{algorithm} ~ form{}.mcf => {formula}",
                index + 1
            );
        }
    }

    #[test]
    fn test_naive() {
        test(Algorithm::Naive)
    }

    #[test]
    fn test_emerson_lei() {
        test(Algorithm::EmersonLei)
    }
}
