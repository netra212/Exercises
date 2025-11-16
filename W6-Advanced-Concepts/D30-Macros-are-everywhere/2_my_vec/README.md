+++
title = "config list"
description = "Exercise for creating a custom config collection macro"
+++

## Background & Objectives

Learn how to create declarative macros in Rust using `macro_rules!`. Understand how macros work at compile time to generate repetitive code patterns. This exercise demonstrates how to implement a macro for collecting configuration settings into a Vec.

## Specs

Complete the TODOs in `src/main.rs` to implement a custom `config_list!` macro:

1. `config_list!` macro: Create a declarative macro that accepts a comma-separated list of configuration settings and creates a `Vec` containing those settings
   - The macro should handle any number of settings (including zero)
   - It should work with any type that can be pushed into a `Vec`
   - Use the `$($setting:expr),*` pattern to capture variable numbers of arguments
   - Generate code that creates a new `Vec` and pushes each setting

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
- Expression fragments (`$setting:expr`)
- Compile-time code generation
- Building collection macros for configuration management
