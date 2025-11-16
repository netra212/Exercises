+++
title = "Testing Async Code"
description = "Exercise for testing asynchronous functions with tokio::test"
+++

## Background & Objectives

Learn how to write tests for asynchronous functions in Rust using the `#[tokio::test]` attribute. Understand how async functions work, how to handle Results in async contexts, and how to properly test both success and error cases.

## Specs

Complete the TODOs in `src/main.rs` to implement an async function with proper error handling:

1. Implement the `check_inventory` async function signature with proper parameters and return type
2. Add validation to return `Err("Invalid product ID")` when `product_id == 0`
3. Add validation to return `Err("Product not found")` when `product_id == 999`
4. Return a successful result with inventory status for valid product IDs

The function should:
- Be declared as `async fn`
- Take a `u32` parameter called `product_id`
- Return `Result<String, String>`
- Handle three cases: invalid product ID (0), product not found (999), and success (all other product IDs)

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
