+++
title = "closure fn"
description = "Exercise for closure fn"
+++

## Background & Objectives

This exercise teaches you about the Fn trait for closures that can be called multiple times with immutable borrowing. You'll learn how closures capture variables from their environment and how to return closures from functions.

## Specs

Complete the TODOs in `src/main.rs` to practice working with Fn closures:

1. `repeat_message`: Create a closure that captures message and use it to repeat the message the specified number of times
2. `find_items_containing`: Use a closure to filter items that contain the search string
3. `create_formatter`: Return a closure that formats strings with the given prefix
4. `apply_multiple_times`: Apply the same closure multiple times to transform the value

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Fn trait: Closures that can be called multiple times
- Immutable borrowing: Fn closures only borrow immutably from environment
- Multiple calls: Same closure can be invoked many times
- Environment capture: How closures capture variables from their scope
- Fn trait vs FnMut vs FnOnce
- Returning closures with `impl Fn`