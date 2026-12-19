
use ::delta_e::formula::Formula;
use ::delta_e::state_machine::StateMachine;
use ::delta_e::eval::satisfies;
use ::delta_e::eval::Algorithm;

const NUMBER_OF_STATE_MACHINES: usize = 10;

const STATE_MACHINES: [&str; NUMBER_OF_STATE_MACHINES] = [
    include_str!("../data/dining/dining_1.aut"),
    include_str!("../data/dining/dining_2.aut"),
    include_str!("../data/dining/dining_3.aut"),
    include_str!("../data/dining/dining_4.aut"),
    include_str!("../data/dining/dining_5.aut"),
    include_str!("../data/dining/dining_6.aut"),
    include_str!("../data/dining/dining_7.aut"),
    include_str!("../data/dining/dining_8.aut"),
    include_str!("../data/dining/dining_9.aut"),
    include_str!("../data/dining/dining_10.aut"),
];

const NUMBER_OF_FORMULAS: usize = 4;

const FORMULAS: [&str; NUMBER_OF_FORMULAS] = [
    include_str!("../data/dining/invariantly_inevitably_eat.mcf"),
    include_str!("../data/dining/invariantly_plato_starves.mcf"),
    include_str!("../data/dining/invariantly_possibly_eat.mcf"),
    include_str!("../data/dining/plato_infinitely_often_can_eat.mcf"),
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

fn run_test(
    sm: usize, 
    algorithm: &Algorithm,
    f: usize
) {
    let state_machine = StateMachine::try_from(STATE_MACHINES[sm])
        .expect("could not parse state machine from string");

    let formula = Formula::try_from(FORMULAS[f])
        .expect("could not parse formula from string");

    assert_eq!(
        satisfies(
            &state_machine,
            &formula,
            algorithm,
        ),
        OUTCOMES[sm][f],
        "State machine: {}, formula: {}",
        sm + 1,
        f + 1,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! test_case {
        ($name:ident, $algo:expr, $sm:literal, $f:literal) => {
            #[test]
            fn $name() {
                run_test($sm, $algo, $f);
            }
        };

        ($name:ident, $algo:expr, $sm:literal, $f:literal, ignore) => {
            #[test]
            #[ignore = "Long-running test"]
            fn $name() {
                run_test($sm, $algo, $f);
            }
        };
    }

    // Naive Algorithm

    // State machine 1
    test_case!(naive_dining_1_f1, &Algorithm::Naive, 0, 0);
    test_case!(naive_dining_1_f2, &Algorithm::Naive, 0, 1);
    test_case!(naive_dining_1_f3, &Algorithm::Naive, 0, 2);
    test_case!(naive_dining_1_f4, &Algorithm::Naive, 0, 3);

    // State machine 2
    test_case!(naive_dining_2_f1, &Algorithm::Naive, 1, 0);
    test_case!(naive_dining_2_f2, &Algorithm::Naive, 1, 1);
    test_case!(naive_dining_2_f3, &Algorithm::Naive, 1, 2);
    test_case!(naive_dining_2_f4, &Algorithm::Naive, 1, 3);

    // State machine 3
    test_case!(naive_dining_3_f1, &Algorithm::Naive, 2, 0);
    test_case!(naive_dining_3_f2, &Algorithm::Naive, 2, 1);
    test_case!(naive_dining_3_f3, &Algorithm::Naive, 2, 2);
    test_case!(naive_dining_3_f4, &Algorithm::Naive, 2, 3);

    // State machine 4
    test_case!(naive_dining_4_f1, &Algorithm::Naive, 3, 0);
    test_case!(naive_dining_4_f2, &Algorithm::Naive, 3, 1);
    test_case!(naive_dining_4_f3, &Algorithm::Naive, 3, 2);
    test_case!(naive_dining_4_f4, &Algorithm::Naive, 3, 3);

    // State machine 5
    test_case!(naive_dining_5_f1, &Algorithm::Naive, 4, 0);
    test_case!(naive_dining_5_f2, &Algorithm::Naive, 4, 1);
    test_case!(naive_dining_5_f3, &Algorithm::Naive, 4, 2);
    test_case!(naive_dining_5_f4, &Algorithm::Naive, 4, 3);


    // State machine 6
    test_case!(naive_dining_6_f1, &Algorithm::Naive, 5, 0);
    test_case!(naive_dining_6_f2, &Algorithm::Naive, 5, 1);
    test_case!(naive_dining_6_f3, &Algorithm::Naive, 5, 2);
    test_case!(naive_dining_6_f4, &Algorithm::Naive, 5, 3);

    // State machines 7-10: long-running tests (ignored by default)

    // State machine 7
    test_case!(naive_dining_7_f1, &Algorithm::Naive, 6, 0, ignore);
    test_case!(naive_dining_7_f2, &Algorithm::Naive, 6, 1, ignore);
    test_case!(naive_dining_7_f3, &Algorithm::Naive, 6, 2, ignore);
    test_case!(naive_dining_7_f4, &Algorithm::Naive, 6, 3, ignore);

    // State machine 8
    test_case!(naive_dining_8_f1, &Algorithm::Naive, 7, 0, ignore);
    test_case!(naive_dining_8_f2, &Algorithm::Naive, 7, 1, ignore);
    test_case!(naive_dining_8_f3, &Algorithm::Naive, 7, 2, ignore);
    test_case!(naive_dining_8_f4, &Algorithm::Naive, 7, 3, ignore);

    // State machine 9
    test_case!(naive_dining_9_f1, &Algorithm::Naive, 8, 0, ignore);
    test_case!(naive_dining_9_f2, &Algorithm::Naive, 8, 1, ignore);
    test_case!(naive_dining_9_f3, &Algorithm::Naive, 8, 2, ignore);
    test_case!(naive_dining_9_f4, &Algorithm::Naive, 8, 3, ignore);

    // State machine 10
    test_case!(naive_dining_10_f1, &Algorithm::Naive, 9, 0, ignore);
    test_case!(naive_dining_10_f2, &Algorithm::Naive, 9, 1, ignore);
    test_case!(naive_dining_10_f3, &Algorithm::Naive, 9, 2, ignore);
    test_case!(naive_dining_10_f4, &Algorithm::Naive, 9, 3, ignore);

    // Fast Algorithm

    // State machine 1
    test_case!(fast_dining_1_f1, &Algorithm::Fast, 0, 0);
    test_case!(fast_dining_1_f2, &Algorithm::Fast, 0, 1);
    test_case!(fast_dining_1_f3, &Algorithm::Fast, 0, 2);
    test_case!(fast_dining_1_f4, &Algorithm::Fast, 0, 3);

    // State machine 2
    test_case!(fast_dining_2_f1, &Algorithm::Fast, 1, 0);
    test_case!(fast_dining_2_f2, &Algorithm::Fast, 1, 1);
    test_case!(fast_dining_2_f3, &Algorithm::Fast, 1, 2);
    test_case!(fast_dining_2_f4, &Algorithm::Fast, 1, 3);

    // State machine 3
    test_case!(fast_dining_3_f1, &Algorithm::Fast, 2, 0);
    test_case!(fast_dining_3_f2, &Algorithm::Fast, 2, 1);
    test_case!(fast_dining_3_f3, &Algorithm::Fast, 2, 2);
    test_case!(fast_dining_3_f4, &Algorithm::Fast, 2, 3);

    // State machine 4
    test_case!(fast_dining_4_f1, &Algorithm::Fast, 3, 0);
    test_case!(fast_dining_4_f2, &Algorithm::Fast, 3, 1);
    test_case!(fast_dining_4_f3, &Algorithm::Fast, 3, 2);
    test_case!(fast_dining_4_f4, &Algorithm::Fast, 3, 3);

    // State machine 5
    test_case!(fast_dining_5_f1, &Algorithm::Fast, 4, 0);
    test_case!(fast_dining_5_f2, &Algorithm::Fast, 4, 1);
    test_case!(fast_dining_5_f3, &Algorithm::Fast, 4, 2);
    test_case!(fast_dining_5_f4, &Algorithm::Fast, 4, 3);


    // State machine 6
    test_case!(fast_dining_6_f1, &Algorithm::Fast, 5, 0);
    test_case!(fast_dining_6_f2, &Algorithm::Fast, 5, 1);
    test_case!(fast_dining_6_f3, &Algorithm::Fast, 5, 2);
    test_case!(fast_dining_6_f4, &Algorithm::Fast, 5, 3);

    // State machines 7-10: long-running tests (ignored by default)

    // State machine 7
    test_case!(fast_dining_7_f1, &Algorithm::Fast, 6, 0, ignore);
    test_case!(fast_dining_7_f2, &Algorithm::Fast, 6, 1, ignore);
    test_case!(fast_dining_7_f3, &Algorithm::Fast, 6, 2, ignore);
    test_case!(fast_dining_7_f4, &Algorithm::Fast, 6, 3, ignore);

    // State machine 8
    test_case!(fast_dining_8_f1, &Algorithm::Fast, 7, 0, ignore);
    test_case!(fast_dining_8_f2, &Algorithm::Fast, 7, 1, ignore);
    test_case!(fast_dining_8_f3, &Algorithm::Fast, 7, 2, ignore);
    test_case!(fast_dining_8_f4, &Algorithm::Fast, 7, 3, ignore);

    // State machine 9
    test_case!(fast_dining_9_f1, &Algorithm::Fast, 8, 0, ignore);
    test_case!(fast_dining_9_f2, &Algorithm::Fast, 8, 1, ignore);
    test_case!(fast_dining_9_f3, &Algorithm::Fast, 8, 2, ignore);
    test_case!(fast_dining_9_f4, &Algorithm::Fast, 8, 3, ignore);

    // State machine 10
    test_case!(fast_dining_10_f1, &Algorithm::Fast, 9, 0, ignore);
    test_case!(fast_dining_10_f2, &Algorithm::Fast, 9, 1, ignore);
    test_case!(fast_dining_10_f3, &Algorithm::Fast, 9, 2, ignore);
    test_case!(fast_dining_10_f4, &Algorithm::Fast, 9, 3, ignore);
}
