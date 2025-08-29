+++
title = "Testing Async Code"
description = "Exercise for testing asynchronous functions with tokio::test"
+++

## Background & Objectives

Learn how to write tests for asynchronous functions in Rust using the `#[tokio::test]` attribute. Understand how async functions work, how to handle Results in async contexts, and how to properly test both success and error cases.

## Specs

Complete the TODOs in `src/main.rs` to implement an async function with proper error handling:

1. Implement the `fetch_data` async function signature with proper parameters and return type
2. Add validation to return `Err("Invalid ID")` when `id == 0`
3. Add validation to return `Err("Not found")` when `id == 999`
4. Return a successful result with a formatted string for valid IDs

The function should:
- Be declared as `async fn`
- Take a `u32` parameter called `id`
- Return `Result<String, String>`
- Handle three cases: invalid ID (0), not found (999), and success (all other IDs)

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Writing async functions with the `async` keyword
- Testing async code with `#[tokio::test]`
- Using `.await` to call async functions
- Handling `Result` types in async contexts
- Error handling patterns in async Rust
- The difference between sync and async testing
