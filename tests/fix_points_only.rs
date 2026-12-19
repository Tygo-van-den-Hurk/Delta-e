use ::delta_e::formula::Formula;
use ::delta_e::state_machine::StateMachine;
use ::delta_e::eval::naive::satisfies;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_naive() {
        let input = include_str!("../data/fix_points_only/test.aut");
        let state_machine = StateMachine::try_from(input)
            .expect("could not parse state machine from string");

        let formulas: Vec<(Formula<'static>, bool)> = [
            (include_str!("../data/fix_points_only/form1.mcf"), true),
            (include_str!("../data/fix_points_only/form2.mcf"), false),
            (include_str!("../data/fix_points_only/form3.mcf"), true),
            (include_str!("../data/fix_points_only/form4.mcf"), false),
            (include_str!("../data/fix_points_only/form5.mcf"), false),
        ].into_iter()
            .map(|(string, result)| (
                Formula::try_from(string)
                    .expect("could not parse formula from definition"),
                result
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
