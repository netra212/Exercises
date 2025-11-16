+++
title = "test simple"
description = "Exercise for basic testing with Result types"
+++

## Background & Objectives

Learn how to write basic unit tests in Rust using the built-in test framework. Understand how to test functions that return Result types and verify both success and error cases using assertions.

## Specs

Complete the TODOs in `src/main.rs` to implement product price validation with error handling:

1. `validate_price` function signature: Implement the function that takes one f64 parameter (price) and returns Result<f64, String>
2. Invalid price validation: Add error handling to return Err with message "Price must be greater than zero" for prices <= 0.0
3. Expensive price validation: Add error handling to return Err with message "Price cannot exceed $10,000" for prices > 10000.0
4. Successful validation: Return Ok(price) for valid prices (0.0 < price <= 10000.0)

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Writing unit tests with #[test] attribute
- Using Result type for error handling
- Testing with assertions (assert_eq!, assert!)
- Testing both success and error cases
- Organizing tests in a test module
