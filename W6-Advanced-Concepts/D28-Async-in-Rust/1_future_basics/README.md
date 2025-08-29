+++
title = "future basics"
description = "Exercise for understanding Future basics and lazy evaluation"
+++

## Background & Objectives

Learn the fundamental difference between regular functions and async functions in Rust. Understand how Futures work as lazy computations that don't execute until awaited, and grasp the concept of the async/await pattern.

## Specs

Complete the TODOs in `src/main.rs` to implement async basics:

1. `regular_function`: Implement a regular synchronous function that prints and returns immediately
2. `async_function`: Implement an async function that returns a Future (lazy evaluation)
3. `main` function: Demonstrate the difference between calling a regular function and calling/awaiting an async function

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Difference between regular and async functions
- Futures as lazy computations (zero-cost abstractions)
- The `.await` keyword to execute Futures
- Tokio runtime for executing async code
- Understanding when code actually executes vs when Futures are created
