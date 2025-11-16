use criterion::{black_box, criterion_group, criterion_main, Criterion};
use W6_D27_04_test_benchmark::{filter_customers_push, filter_customers_with_capacity, Customer};

fn create_test_customers(n: usize) -> Vec<Customer> {
    (0..n)
        .map(|i| Customer {
            id: i as u32,
            name: format!("Customer {}", i),
            // Every 3rd customer is premium (total_spent > 1000)
            total_spent: if i % 3 == 0 { 1500.0 } else { 500.0 },
        })
        .collect()
}

fn benchmark_filter_push(c: &mut Criterion) {
    let customers = create_test_customers(1000);
    c.bench_function("filter_customers_push 1000", |b| {
        b.iter(|| filter_customers_push(black_box(&customers)))
    });
}

fn benchmark_filter_with_capacity(c: &mut Criterion) {
    let customers = create_test_customers(1000);
    c.bench_function("filter_customers_with_capacity 1000", |b| {
        b.iter(|| filter_customers_with_capacity(black_box(&customers)))
    });
}

criterion_group!(benches, benchmark_filter_push, benchmark_filter_with_capacity);
criterion_main!(benches);
