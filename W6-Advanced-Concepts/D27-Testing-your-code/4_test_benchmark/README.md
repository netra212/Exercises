+++
title = "test benchmark"
description = "Exercise for benchmarking and performance testing with Criterion"
+++

## Background & Objectives

Learn how to write benchmarks in Rust using the Criterion library to measure and compare the performance of different implementations. Understand the importance of pre-allocating memory for collections and how it affects performance.

## Specs

Complete the TODOs in `src/lib.rs` to implement two vector creation functions:

1. `vec_without_capacity`: Create a vector without pre-allocation
   - Use `Vec::new()` to create an empty vector
   - Push numbers from 0 to n-1 into the vector using a loop
   - Return the vector containing all elements

2. `vec_with_capacity`: Create a vector with pre-allocation
   - Use `Vec::with_capacity(n)` to pre-allocate space for n elements
   - Push numbers from 0 to n-1 into the vector using a loop
   - Return the vector containing all elements

Both functions should produce identical results, but `vec_with_capacity` should be significantly faster due to avoiding multiple memory reallocations.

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

The benchmark results will show the performance difference between the two implementations. You should see that `vec_with_capacity` is faster because it avoids multiple memory reallocations.

## Key Concepts

- Performance testing with Criterion
- Memory allocation and reallocation in Rust
- Vector capacity vs length
- Pre-allocation optimization
- Benchmarking best practices
- Using `black_box` to prevent compiler optimizations in benchmarks
