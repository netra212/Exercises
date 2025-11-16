+++
title = "threads order fulfillment"
description = "Exercise for understanding thread spawning and parallelism basics"
+++

## Background & Objectives

Learn the fundamentals of multi-threading in Rust. Understand how to spawn threads, wait for their completion, and see the performance benefits of parallel execution compared to sequential execution using a warehouse order fulfillment scenario.

## Specs

Complete the TODOs in `src/main.rs` to implement multi-threading:

1. `multi_thread_example` function: Use `thread::spawn()` to create three threads that run warehouse tasks in parallel
2. `multi_thread_example` function: Use `.join()` to wait for all threads to complete before calculating elapsed time

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Sequential vs parallel execution (one worker vs warehouse team)
- Using `thread::spawn()` to create new threads
- Thread handles and the `.join()` method
- Understanding thread completion and synchronization
- Performance benefits of multi-threading for independent tasks
