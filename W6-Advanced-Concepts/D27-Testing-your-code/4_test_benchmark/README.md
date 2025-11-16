+++
title = "test benchmark"
description = "Exercise for benchmarking and performance testing with Criterion"
+++

## Background & Objectives

Learn how to write benchmarks in Rust using the Criterion library to measure and compare the performance of different implementations. Understand the importance of pre-allocating memory for collections and how it affects performance.

## Specs

Complete the TODOs in `src/lib.rs` to implement two customer filtering functions:

1. `filter_customers_push`: Filter customers without pre-allocation
   - Use `Vec::new()` to create an empty result vector
   - Loop through customers and push premium customers (total_spent > 1000.0) into the result
   - Return the vector containing filtered customers

2. `filter_customers_with_capacity`: Filter customers with pre-allocation
   - Estimate capacity: assume ~30% of customers are premium (customers.len() / 3)
   - Use `Vec::with_capacity()` to pre-allocate estimated space
   - Loop through customers and push premium customers (total_spent > 1000.0) into the result
   - Return the vector containing filtered customers

Both functions should produce identical results, but `filter_customers_with_capacity` should be faster due to avoiding multiple memory reallocations during the filtering process.

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

### Run Benchmarks

```bash
cargo bench
```

The benchmark results will show the performance difference between the two implementations. You should see that `filter_customers_with_capacity` is faster because it avoids multiple memory reallocations during the filtering process.

## Key Concepts

- Performance testing with Criterion
- Memory allocation and reallocation in Rust
- Vector capacity vs length
- Pre-allocation optimization
- Benchmarking best practices
- Using `black_box` to prevent compiler optimizations in benchmarks
