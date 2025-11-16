+++
title = "env vars"
description = "Exercise for creating a custom environment variables macro"
+++

## Background & Objectives

Learn how to create a declarative macro that simplifies HashMap creation with a more readable syntax for environment variables. Understand macro patterns, repetition, and how to generate code that expands into standard Rust constructs.

## Specs

Complete the TODOs in `src/main.rs` to implement a custom `env_vars!` macro:

1. Define the macro pattern: Create a pattern that accepts key-value pairs with `=>` separators for environment variable names and values
2. Implement the macro body: Use repetition to insert all key-value pairs into a HashMap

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
- Pattern matching in macros with `$()` syntax
- Macro repetition with `*` for zero or more items
- Using `,` as separators in macro patterns
- Expanding macros to generate Rust code
- Creating domain-specific syntax with macros
