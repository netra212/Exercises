+++
title = "closure basics"
description = "Exercise for closure basics"
+++

## Background & Objectives

This exercise introduces you to closures in Rust, teaching you basic closure syntax, how to use closures with functions, and how closures capture variables from their environment.

## Specs

Complete the TODOs in `src/main.rs` to practice working with closures:

1. `apply_to_numbers`: Apply the closure to each number in the vector and return a new vector with transformed values
2. `count_matching`: Count how many items in the slice match the predicate closure
3. `create_greeting_closure`: Return a closure that captures the greeting and formats it with a name

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Closure syntax: `|parameters| expression`
- Closure traits: `Fn`, `FnMut`, `FnOnce`
- Environment capture and `move` keyword
- `impl Fn` parameter syntax
- `Box<dyn Fn>` return types