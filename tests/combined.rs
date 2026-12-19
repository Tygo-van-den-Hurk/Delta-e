use ::delta_e::formula::Formula;
use ::delta_e::state_machine::StateMachine;
use ::delta_e::eval::naive::satisfies;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_naive() {
        let input = include_str!("../data/combined/test.aut");
        let state_machine = StateMachine::try_from(input)
            .expect("could not parse state machine definition");

        let formulas: Vec<(Formula<'static>, bool)> = [
            (include_str!("../data/combined/form1.mcf"), true),
            (include_str!("../data/combined/form2.mcf"), true),
            (include_str!("../data/combined/form3.mcf"), true),
            (include_str!("../data/combined/form4.mcf"), true),
            (include_str!("../data/combined/form5.mcf"), false),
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
                    state_machine.initial_state(),
                ),
                result,
                "form{}.mcf => {formula}",
                index + 1
            );
        }
    }
}
