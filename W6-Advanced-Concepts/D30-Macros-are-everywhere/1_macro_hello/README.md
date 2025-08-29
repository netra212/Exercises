+++
title = "macro hello"
description = "Exercise for creating a simple declarative macro with pattern matching"
+++

## Background & Objectives

Learn how to define and use declarative macros in Rust using `macro_rules!`. Understand how macros enable code generation at compile-time through pattern matching, and how they differ from functions by operating on syntax rather than values.

## Specs

Complete the TODOs in `src/main.rs` to implement a simple greeting macro:

1. Define the `say_hello!` macro with an empty pattern `()` that prints "Hello!"
2. Add a second pattern `($name:expr)` that accepts a name expression and prints "Hello, {name}!"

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
