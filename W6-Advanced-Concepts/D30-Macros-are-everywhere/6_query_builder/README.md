+++
title = "access log query"
description = "Exercise for building an access log query macro using macro_rules!"
+++

## Background & Objectives

Learn how to create flexible query builders for access logs using Rust's declarative macros (`macro_rules!`). Understand how macros can match multiple patterns to provide different functionality based on the input syntax.

## Specs

Complete the TODOs in `src/main.rs` to implement an access log query macro:

1. Basic query macro: Implement the simple `access_log!` pattern that takes only a table name
2. WHERE clause pattern: Implement the `access_log!` pattern with a WHERE clause using pattern matching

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
