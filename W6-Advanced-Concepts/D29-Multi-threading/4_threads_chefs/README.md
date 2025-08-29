+++
title = "threads chefs"
description = "Exercise demonstrating multi-threading with a restaurant kitchen analogy"
+++

## Background & Objectives

Learn how to use threads in Rust to execute tasks in parallel. This exercise demonstrates the performance benefits of multi-threading by comparing sequential execution (one chef) versus parallel execution (multiple chefs) in a restaurant kitchen scenario.

## Specs

Complete the TODOs in `src/main.rs` to implement multi-threaded cooking:

1. `single_chef` function: Implement sequential execution where one chef cooks all dishes one by one, measuring the total time
2. `multiple_chefs` function: Implement parallel execution using `thread::spawn` to have multiple chefs cook simultaneously, measuring the total time
3. `cook_*` functions: Implement the three cooking functions (burger, pasta, salad) that simulate cooking time with `thread::sleep`

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Creating threads with `thread::spawn`
- Joining threads with `.join()`
- Thread safety and ownership
- Parallel execution vs sequential execution
- Performance measurement with `Instant` and `Duration`
- Real-world analogy for understanding concurrency benefits
