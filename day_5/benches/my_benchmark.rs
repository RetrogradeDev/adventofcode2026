use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

use day_5::{calculate, read_input};

fn criterion_benchmark(c: &mut Criterion) {
    let buttons = read_input();

    c.bench_function("calc", |b| b.iter(|| calculate(black_box(buttons.clone()))));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
