+++
title = "query builder"
description = "Exercise for building a SQL query builder using macro_rules!"
+++

## Background & Objectives

Learn how to create flexible, type-safe SQL query builders using Rust's declarative macros (`macro_rules!`). Understand how macros can match multiple patterns to provide different functionality based on the input syntax.

## Specs

Complete the TODOs in `src/main.rs` to implement a query builder macro:

1. Basic SELECT macro: Implement the simple `select!` pattern that takes only a table name
2. WHERE clause pattern: Implement the `select!` pattern with a WHERE clause using pattern matching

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
- Pattern matching in macros with multiple arms
- Using `expr` fragment specifier for expressions
- The `format!` macro for string construction
- Building domain-specific languages (DSLs) with macros
