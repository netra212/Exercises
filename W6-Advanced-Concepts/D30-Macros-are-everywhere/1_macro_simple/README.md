+++
title = "macro alert"
description = "Exercise for creating a simple declarative macro with pattern matching"
+++

## Background & Objectives

Learn how to define and use declarative macros in Rust using `macro_rules!`. Understand how macros enable code generation at compile-time through pattern matching, and how they differ from functions by operating on syntax rather than values using a system alert notification scenario.

## Specs

Complete the TODOs in `src/main.rs` to implement a simple alert macro:

1. Define the `alert!` macro with an empty pattern `()` that prints "🔔 Alert: System notification"
2. Add a second pattern `($level:expr)` that accepts a severity level expression and prints "🔔 Alert: {level}"

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- `macro_rules!` for defining declarative macros
- Pattern matching in macros with `() => { }` syntax
- Macro arguments with fragment specifiers (e.g., `$name:expr`)
- How macros expand at compile-time before type checking
- The difference between macros and functions
