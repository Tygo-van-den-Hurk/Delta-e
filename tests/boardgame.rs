use ::delta_e::formula::Formula;
use ::delta_e::state_machine::StateMachine;
use ::delta_e::eval::Algorithm;
use ::delta_e::eval::satisfies;

const NUMBER_OF_STATE_MACHINES: usize = 10;

const STATE_MACHINES: [&str; NUMBER_OF_STATE_MACHINES] = [
    include_str!("../data/boardgame/robots_50.aut"),
    include_str!("../data/boardgame/robots_100.aut"),
    include_str!("../data/boardgame/robots_150.aut"),
    include_str!("../data/boardgame/robots_200.aut"),
    include_str!("../data/boardgame/robots_250.aut"),
    include_str!("../data/boardgame/robots_300.aut"),
    include_str!("../data/boardgame/robots_350.aut"),
    include_str!("../data/boardgame/robots_400.aut"),
    include_str!("../data/boardgame/robots_450.aut"),
    include_str!("../data/boardgame/robots_500.aut"),
];

const NUMBER_OF_FORMULAS: usize = 3;

const FORMULAS: [&str; NUMBER_OF_FORMULAS] = [
    include_str!("../data/boardgame/exists_winning_play.mcf"),
    include_str!("../data/boardgame/player2_wins.mcf"),
    include_str!("../data/boardgame/player2_wins_infinitely_often.mcf"),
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

        ($name:ident, $algo:expr, $sm:expr, $f:expr) => {
            #[test]
            fn $name() {
                let state_machine = StateMachine::try_from(STATE_MACHINES[$sm])
                    .expect("could not parse state machine definition");
                let formula = Formula::try_from(FORMULAS[$f])
                    .expect("could not parse formula definition");

                assert_eq!(
                    satisfies(
                        &state_machine, 
                        &formula,
                        &$algo,
                    ),
                    OUTCOMES[$sm][$f],
                    "State machine: robots_{}, formula: {}",
                    ($sm + 1) * 50,
                    $f + 1,
                );
            }
        };

        ($name:ident, $algo:expr, $sm:expr, $f:expr, ignored) => {
            #[test]
            #[ignore = "Long-running test"]
            fn $name() {
                let state_machine = StateMachine::try_from(STATE_MACHINES[$sm])
                    .expect("could not parse state machine definition");
                let formula = Formula::try_from(FORMULAS[$f])
                    .expect("could not parse formula definition");

                assert_eq!(
                    satisfies(
                        &state_machine, 
                        &formula,
                        &$algo,
                    ),
                    OUTCOMES[$sm][$f],
                    "State machine: robots_{}, formula: {}",
                    ($sm + 1) * 50,
                    $f + 1,
                );
            }
        };
    }

    // Naive Algorithm

    test_case!(naive_robots_50_f1, Algorithm::Naive, 0, 0);
    test_case!(naive_robots_50_f2, Algorithm::Naive, 0, 1);
    test_case!(naive_robots_50_f3, Algorithm::Naive, 0, 2);

    test_case!(naive_robots_100_f1, Algorithm::Naive, 1, 0);
    test_case!(naive_robots_100_f2, Algorithm::Naive, 1, 1);
    test_case!(naive_robots_100_f3, Algorithm::Naive, 1, 2);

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

    // Fast Algorithm
    
    test_case!(fast_robots_50_f1, Algorithm::Fast, 0, 0);
    test_case!(fast_robots_50_f2, Algorithm::Fast, 0, 1);
    test_case!(fast_robots_50_f3, Algorithm::Fast, 0, 2);

    test_case!(fast_robots_100_f1, Algorithm::Fast, 1, 0);
    test_case!(fast_robots_100_f2, Algorithm::Fast, 1, 1);
    test_case!(fast_robots_100_f3, Algorithm::Fast, 1, 2);

    test_case!(fast_robots_150_f1, Algorithm::Fast, 2, 0, ignored);
    test_case!(fast_robots_150_f2, Algorithm::Fast, 2, 1, ignored);
    test_case!(fast_robots_150_f3, Algorithm::Fast, 2, 2, ignored);

    test_case!(fast_robots_200_f1, Algorithm::Fast, 3, 0, ignored);
    test_case!(fast_robots_200_f2, Algorithm::Fast, 3, 1, ignored);
    test_case!(fast_robots_200_f3, Algorithm::Fast, 3, 2, ignored);

    test_case!(fast_robots_250_f1, Algorithm::Fast, 4, 0, ignored);
    test_case!(fast_robots_250_f2, Algorithm::Fast, 4, 1, ignored);
    test_case!(fast_robots_250_f3, Algorithm::Fast, 4, 2, ignored);

    test_case!(fast_robots_300_f1, Algorithm::Fast, 5, 0, ignored);
    test_case!(fast_robots_300_f2, Algorithm::Fast, 5, 1, ignored);
    test_case!(fast_robots_300_f3, Algorithm::Fast, 5, 2, ignored);

    test_case!(fast_robots_350_f1, Algorithm::Fast, 6, 0, ignored);
    test_case!(fast_robots_350_f2, Algorithm::Fast, 6, 1, ignored);
    test_case!(fast_robots_350_f3, Algorithm::Fast, 6, 2, ignored);

    test_case!(fast_robots_400_f1, Algorithm::Fast, 7, 0, ignored);
    test_case!(fast_robots_400_f2, Algorithm::Fast, 7, 1, ignored);
    test_case!(fast_robots_400_f3, Algorithm::Fast, 7, 2, ignored);

    test_case!(fast_robots_450_f1, Algorithm::Fast, 8, 0, ignored);
    test_case!(fast_robots_450_f2, Algorithm::Fast, 8, 1, ignored);
    test_case!(fast_robots_450_f3, Algorithm::Fast, 8, 2, ignored);

    test_case!(fast_robots_500_f1, Algorithm::Fast, 9, 0, ignored);
    test_case!(fast_robots_500_f2, Algorithm::Fast, 9, 1, ignored);
    test_case!(fast_robots_500_f3, Algorithm::Fast, 9, 2, ignored);
}
