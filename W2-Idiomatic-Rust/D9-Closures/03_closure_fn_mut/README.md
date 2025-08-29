+++
title = "closure fn mut"
description = "Exercise for closure fn mut"
+++

## Background & Objectives

This exercise teaches you about the FnMut trait for closures that can mutate their captured variables. You'll learn how to create stateful closures that maintain and modify state between calls.

## Specs

Complete the TODOs in `src/main.rs` to practice working with FnMut closures:

1. `create_counter`: Create a closure that maintains and increments a counter, returning the incremented value each time
2. `accumulate_values`: Return a closure that accumulates values with running sum
3. `create_history_tracker`: Create a closure that tracks history of all added items

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- FnMut trait: Closures that can mutate captured variables
- Mutable borrowing: FnMut closures borrow mutably from environment
- Stateful closures: Maintaining state between closure calls
- Move semantics: Often need `move` keyword with mutable state
- FnMut trait vs Fn vs FnOnce
- Mutable references in closure parameters