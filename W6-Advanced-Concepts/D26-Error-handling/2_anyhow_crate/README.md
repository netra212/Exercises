+++
title = "anyhow crate"
description = "Exercise for using the anyhow crate for error handling"
+++

## Background & Objectives

Learn how to use the `anyhow` crate to simplify error handling in Rust. Understand the benefits of `anyhow::Result`, the `.context()` method for adding error context, and `bail!` for early returns with custom error messages.

## Specs

Complete the TODOs in `src/main.rs` to implement error handling with anyhow:

1. `parse_price_with` function: Use `.context()` to add error context when parsing the string to f64
2. `parse_price_with` validation: Use `anyhow::bail!()` to return an error if price is out of range ($0-$10,000)

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- `anyhow::Result<T>` as a simpler alternative to `Result<T, E>`
- Using `.context()` to add descriptive error messages
- Using `anyhow::bail!()` for early error returns
- Error propagation with the `?` operator
- Comparing manual error handling vs anyhow
