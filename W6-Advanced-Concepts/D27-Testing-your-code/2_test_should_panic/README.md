+++
title = "test should panic"
description = "Exercise for testing panic behavior with #[should_panic] attribute"
+++

## Background & Objectives

Learn how to test functions that are expected to panic using Rust's `#[should_panic]` attribute. This is essential for testing error conditions and ensuring your code fails gracefully when given invalid inputs.

## Specs

Complete the TODOs in `src/main.rs` to implement panic testing:

1. `get_item`: Implement a function that accesses a vector by index
   - Create a function that takes `index: usize` as parameter
   - Return `i32` by accessing a vector at the given index
   - Create a vector with at least 3 elements inside the function
   - Access the vector using the index parameter (will panic if out of bounds)

2. `test_invalid_index`: Write a test with `#[should_panic]` attribute
   - Mark the test function with `#[test]` and `#[should_panic]`
   - Call `get_item()` with an index that is out of bounds
   - The test should PASS because the function panics as expected

3. `test_panic_message`: Use `#[should_panic(expected = "...")]` to verify panic message
   - Mark the test function with `#[test]` and `#[should_panic(expected = "...")]`
   - Call `get_item()` with an out of bounds index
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
