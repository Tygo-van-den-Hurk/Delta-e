use ::delta_e::formula::Formula;
use ::delta_e::state_machine::StateMachine;
use ::delta_e::eval::satisfies;
use ::delta_e::eval::Algorithm;

#[cfg(test)]
mod tests {
    use super::*;

    fn test(algorithm: Algorithm) {
        let input = include_str!("../data/modal_operators/test.aut");
        let state_machine = StateMachine::try_from(input)
            .expect("could not parse state machine.");

        let formulas: Vec<(Formula<'static>, bool)> = [
            (include_str!("../data/modal_operators/form1.mcf"), true),
            (include_str!("../data/modal_operators/form2.mcf"), true),
            (include_str!("../data/modal_operators/form3.mcf"), false),
            (include_str!("../data/modal_operators/form4.mcf"), false),
            (include_str!("../data/modal_operators/form5.mcf"), false),
        ].into_iter()
            .map(|(string, result)| (
                Formula::try_from(string)
                    .expect("could not parse formula"), 
                result,
            )).collect();

        for (index, (formula, result)) in formulas.into_iter().enumerate() {
            assert_eq!(
                satisfies(
                    &state_machine,
                    &formula,
                    &algorithm,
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
