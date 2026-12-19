use ::delta_e::formula::Formula;
use ::delta_e::state_machine::StateMachine;
use ::delta_e::eval::satisfies;
use ::delta_e::eval::Algorithm;

#[cfg(test)]
mod tests {
    use super::*;

    fn test(algorithm: Algorithm) {
        let input = include_str!("../data/boolean/test.aut");
        let state_machine = StateMachine::try_from(input)
            .expect("could not parse state machine definition");

        let formulas: Vec<(Formula<'static>, bool)> = [
            (include_str!("../data/boolean/form1.mcf"), false),
            (include_str!("../data/boolean/form2.mcf"), true),
            (include_str!("../data/boolean/form3.mcf"), false),
            (include_str!("../data/boolean/form4.mcf"), false),
            (include_str!("../data/boolean/form5.mcf"), true),
            (include_str!("../data/boolean/form6.mcf"), true),
            (include_str!("../data/boolean/form7.mcf"), false),
            (include_str!("../data/boolean/form8.mcf"), true),
            (include_str!("../data/boolean/form9.mcf"), true),
        ].into_iter()
            .map(|(string, result)| (
                Formula::try_from(string).unwrap(), 
                result
            )).collect();

        for (index, (formula, result)) in formulas.into_iter().enumerate() {
            assert_eq!(
                satisfies(
                    &state_machine, 
                    &formula,
                    &algorithm
                ),
                result,
                "form{}.mcf => {formula}",
                index + 1
            );
        }
    }

    #[test]
    fn test_naive() {
        test(Algorithm::Naive)
    }

    #[test]
    fn test_fast() {
        test(Algorithm::Fast)
    }
}
