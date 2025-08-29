+++
title = "retry connection"
description = "Exercise for implementing retry logic with macros"
+++

## Background & Objectives

Learn how to use declarative macros to implement retry logic for unstable operations. Understand how macros can reduce code duplication and make retry patterns reusable across different scenarios.

## Specs

Complete the TODOs in `src/main.rs` to implement a retry macro:

1. `retry!` macro: Define a macro that accepts a code expression and a retry count
   - The macro should execute the code expression up to `n` times
   - On success (Ok variant), break the loop and return the successful value
   - On failure (Err variant), print the attempt number and error, then retry
   - After all attempts fail, return the final error
2. `unstable_operation` function: Implement a function that simulates a flaky network call
   - Randomly return Ok("Success!".to_string()) or Err("Connection failed")
3. Use the retry macro in main to retry the unstable operation 3 times

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Declarative macros with macro_rules!
- Macro syntax and pattern matching
- Capturing code expressions in macros
- Retry logic patterns
- Handling Result types in macros
- Using macros to reduce code duplication
