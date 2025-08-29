use criterion::{black_box, criterion_group, criterion_main, Criterion};
use W6_D27_04_test_benchmark::{vec_without_capacity, vec_with_capacity};

fn benchmark_without_capacity(c: &mut Criterion) {
    c.bench_function("vec_without_capacity 1000", |b| {
        b.iter(|| vec_without_capacity(black_box(1000)))
    });
}

fn benchmark_with_capacity(c: &mut Criterion) {
    c.bench_function("vec_with_capacity 1000", |b| {
        b.iter(|| vec_with_capacity(black_box(1000)))
    });
}

criterion_group!(benches, benchmark_without_capacity, benchmark_with_capacity);
criterion_main!(benches);
