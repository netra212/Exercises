+++
title = "test simple"
description = "Exercise for basic testing with Result types"
+++

## Background & Objectives

Learn how to write basic unit tests in Rust using the built-in test framework. Understand how to test functions that return Result types and verify both success and error cases using assertions.

## Specs

Complete the TODOs in `src/main.rs` to implement basic division with error handling:

1. `divide` function signature: Implement the function that takes two i32 parameters and returns Result<i32, String>
2. Division by zero error: Add error handling to return Err with message "Cannot divide by zero" when dividing by zero
3. Successful division: Implement the logic to perform division and return Ok with the result for valid inputs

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
