use ::std::hint::black_box;

use ::criterion::Throughput;
use ::criterion::criterion_group;
use ::criterion::criterion_main;
use ::criterion::BenchmarkId;
use ::criterion::Criterion;

use ::delta_e::formula::Formula;
use ::delta_e::state_machine::StateMachine;
use ::delta_e::eval::Algorithm;

struct TestCase<'a> {
    name: &'a str,
    state_machine: StateMachine<'a>,
    formula: Formula<'a>,
}

fn backends(criterion: &mut Criterion) {
    let inputs = [
        (
            "dining_1_eat_inf_often",
            include_str!("../data/dining/dining_1.aut"),
            include_str!("../data/dining/plato_infinitely_often_can_eat.mcf"),
        ),
        (
            "dining_2_eat_inf_often",
            include_str!("../data/dining/dining_2.aut"),
            include_str!("../data/dining/plato_infinitely_often_can_eat.mcf"),
        ),
        (
            "dining_3_eat_inf_often",
            include_str!("../data/dining/dining_3.aut"),
            include_str!("../data/dining/plato_infinitely_often_can_eat.mcf"),
        ),
        //
        (
            "dining_4_invariantly_plato_starves",
            include_str!("../data/dining/dining_4.aut"),
            include_str!("../data/dining/invariantly_plato_starves.mcf"),
        ),
        (
            "dining_1_invariantly_plato_starves",
            include_str!("../data/dining/dining_1.aut"),
            include_str!("../data/dining/invariantly_plato_starves.mcf"),
        ),
        (
            "dining_2_invariantly_plato_starves",
            include_str!("../data/dining/dining_2.aut"),
            include_str!("../data/dining/invariantly_plato_starves.mcf"),
        ),
        (
            "dining_3_invariantly_plato_starves",
            include_str!("../data/dining/dining_3.aut"),
            include_str!("../data/dining/invariantly_plato_starves.mcf"),
        ),
        (
            "dining_4_invariantly_plato_starves",
            include_str!("../data/dining/dining_4.aut"),
            include_str!("../data/dining/invariantly_plato_starves.mcf"),
        ),
    ];

    let cases: Vec<TestCase> = inputs
        .into_iter()
        .map(|(name, aut, mcf)| TestCase {
            name,
            state_machine: StateMachine::try_from(aut)
                .expect("could not parse state machine"),
            formula: Formula::try_from(mcf)
                .expect("could not parse formula"),
        })
        .collect();

    let algorithms = [
        ("naive", Algorithm::Naive),
        ("fast", Algorithm::Fast),
        // ("default", Algorithm::Default),
    ];

    for case in &cases {
        let group_name = format!("eval/{}", case.name);
        let mut group = criterion.benchmark_group(group_name);

        group.sample_size(200)
            .measurement_time(std::time::Duration::from_secs(15))
            .warm_up_time(std::time::Duration::from_secs(5))
            .confidence_level(0.9999);

        group.throughput(Throughput::Elements( 
            case.state_machine.number_of_states() as u64
        ));

        for (name, algorithm) in &algorithms {
            group.bench_with_input(
                BenchmarkId::new("backend", name),
                algorithm,
                |benchmark, algorithm| {
                    benchmark.iter(|| {
                        ::delta_e::eval::satisfies(
                            black_box(&case.state_machine),
                            black_box(&case.formula),
                            black_box(algorithm),
                        )
                    })
                },
            );
        }

        group.finish();
    }
}

criterion_group!(eval, backends);
criterion_main!(eval);
