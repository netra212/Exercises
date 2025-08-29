+++
title = "closure fn once"
description = "Exercise for closure fn once"
+++

## Background & Objectives

This exercise teaches you about the FnOnce trait for closures that can only be called once because they consume captured values. You'll learn about ownership transfer in closures and move semantics.

## Specs

Complete the TODOs in `src/main.rs` to practice working with FnOnce closures:

1. `consume_and_process`: Create a closure that consumes the data and processes it into a single string
2. `move_and_transform`: Return a closure that moves the value and returns it with its length
3. `capture_environment`: Create a closure that captures and consumes the config to produce a result
4. `execute_once`: Execute a FnOnce closure and return its result

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- FnOnce trait: Closures that can only be called once
- Ownership transfer: FnOnce closures consume captured values
- Move semantics: Using `move` keyword with closures
- Single call: FnOnce closures are consumed after one call
- FnOnce trait vs Fn vs FnMut
- Single-use closure patterns