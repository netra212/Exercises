+++
title = "my vec"
description = "Exercise for creating a custom vec! macro"
+++

## Background & Objectives

Learn how to create declarative macros in Rust using `macro_rules!`. Understand how macros work at compile time to generate repetitive code patterns. This exercise demonstrates how to implement a simplified version of Rust's `vec!` macro.

## Specs

Complete the TODOs in `src/main.rs` to implement a custom `my_vec!` macro:

1. `my_vec!` macro: Create a declarative macro that accepts a comma-separated list of elements and creates a `Vec` containing those elements
   - The macro should handle any number of elements (including zero)
   - It should work with any type that can be pushed into a `Vec`
   - Use the `$($element:expr),*` pattern to capture variable numbers of arguments
   - Generate code that creates a new `Vec` and pushes each element

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Declarative macros with `macro_rules!`
- Repetition patterns in macros (`$(...),*`)
- Expression fragments (`$element:expr`)
- Compile-time code generation
- Understanding how Rust's built-in `vec!` macro works
