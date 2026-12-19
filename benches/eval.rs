use ::std::hint::black_box;
use ::criterion::criterion_group;
use ::criterion::criterion_main;
use ::criterion::Criterion;
use ::delta_e::formula::Formula;
use ::delta_e::state_machine::StateMachine;

fn backends(criterion: &mut Criterion) {
    let group_name = "eval";
    let mut group = criterion.benchmark_group(group_name);

    let input = include_str!("../data/dining/dining_5.aut");
    let state_machine = StateMachine::try_from(input)
        .expect("could not parse state machine from input");

    let input = include_str!("../data/dining/plato_infinitely_often_can_eat.mcf");
    let formula = Formula::try_from(input)
        .expect("could not parse formula from input");

    group.bench_function("naive", |benchmark| {
        benchmark.iter(|| ::delta_e::eval::naive::satisfies(
            black_box(&state_machine),
            black_box(&formula),
            black_box(state_machine.initial_state()),
        ))
    });

    group.finish();
}

criterion_group!(eval, backends);
criterion_main!(eval);
