+++
title = "test should panic"
description = "Exercise for testing panic behavior with #[should_panic] attribute"
+++

## Background & Objectives

Learn how to test functions that are expected to panic using Rust's `#[should_panic]` attribute. This is essential for testing error conditions and ensuring your code fails gracefully when given invalid inputs.

## Specs

Complete the TODOs in `src/main.rs` to implement panic testing:

1. `get_product_price`: Implement a function that accesses product prices by ID
   - Create a function that takes `product_id: usize` as parameter
   - Return `f64` by accessing a vector at the given product_id
   - Create a vector with at least 3 prices (e.g., `vec![49.99, 99.99, 149.99]`) inside the function
   - Access the vector using the product_id parameter (will panic if out of bounds)

2. `test_invalid_product_id`: Write a test with `#[should_panic]` attribute
   - Mark the test function with `#[test]` and `#[should_panic]`
   - Call `get_product_price()` with a product_id that is out of bounds
   - The test should PASS because the function panics as expected

3. `test_panic_message`: Use `#[should_panic(expected = "...")]` to verify panic message
   - Mark the test function with `#[test]` and `#[should_panic(expected = "...")]`
   - Call `get_product_price()` with an out of bounds product_id
   - The expected string should match part of the panic message (e.g., "index out of bounds")
   - The test should PASS if the panic message contains the expected text

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Testing panic behavior with `#[should_panic]`
- Verifying specific panic messages with `expected` parameter
- Understanding when panics are the correct error handling approach
- Writing defensive tests for edge cases
- Distinguishing between recoverable errors (Result) and unrecoverable errors (panic)
