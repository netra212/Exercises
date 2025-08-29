+++
title = "Static Lifetime"
description = "Understanding the 'static lifetime and static variables"
+++

## Background & Objectives

This exercise introduces the `'static` lifetime, which indicates that a reference lives for the entire duration of the program. You'll also learn about static variables and why they require `unsafe` when mutable.

## Specs

Complete the TODOs in `src/main.rs` to work with static lifetimes:

1. Return a string literal with a static lifetime
2. Print a message that has a static lifetime
3. Safely increment and return the COUNT static variable using unsafe

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- The `'static` lifetime indicates data that lives for the entire program
- String literals have the `'static` lifetime
- Static variables are stored in the program's data segment
- Mutable static variables require `unsafe` due to potential data races
- Global mutable state should be used sparingly in Rust

## Safety Considerations

When working with `static mut` variables:
- Multiple threads can access them simultaneously
- No borrow checker protection
- Use `unsafe` blocks to acknowledge the risks
- Consider using safer alternatives like `Mutex` or `RwLock` for shared mutable state
