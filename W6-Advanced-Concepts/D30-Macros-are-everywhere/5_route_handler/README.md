+++
title = "metric routes"
description = "Exercise for creating a declarative macro for metric endpoint registration"
+++

## Background & Objectives

Learn how to create declarative macros that simplify repetitive code patterns. In this exercise, you'll build a `metric_route!` macro that provides a clean, DSL-like syntax for registering metrics endpoints, demonstrating how macros can make APIs more ergonomic and expressive.

## Specs

Complete the TODOs in `src/main.rs` to implement the `metric_route!` macro:

1. **GET route handler**: Implement the macro arm that matches `GET $path => $handler` and prints a registration message for GET metric routes
2. **POST route handler**: Implement the macro arm that matches `POST $path => $handler` and prints a registration message for POST metric routes

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Declarative macro syntax with `macro_rules!`
- Pattern matching in macros with different HTTP methods
- Using `$variable:type` syntax for macro parameters
- Macro expansion and code generation
- Creating domain-specific languages (DSLs) with macros
