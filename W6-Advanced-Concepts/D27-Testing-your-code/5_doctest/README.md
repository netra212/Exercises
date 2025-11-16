+++
title = "Documentation Tests (Doctests)"
description = "Exercise for writing and running documentation tests in Rust"
+++

## Background & Objectives

Learn how to write documentation tests (doctests) in Rust. Documentation tests are code examples in doc comments that are automatically compiled and run as tests. They serve dual purposes: providing executable examples for users and ensuring your documentation stays accurate.

## Specs

Complete the TODOs in `src/lib.rs` to add documentation tests:

1. `format_price` function: Add two doctest examples in the doc comment
   - Test formatting a price (e.g., 49.99 → "$49.99")
   - Test formatting a round number (e.g., 1000.0 → "$1000.00")

2. `calculate_total` function: Add two doctest examples in the doc comment
   - Test successful calculation (e.g., $49.99 × 3 = Ok(149.97))
   - Test quantity zero returns error (e.g., $49.99 × 0 is Err)

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

This will run both regular tests and doctests.

## Key Concepts

- Documentation comments with `///` support code examples
- Code blocks in doc comments are automatically compiled and run as tests
- Use `# use crate_name::function_name;` to import items in doctests
- Use `assert_eq!` to verify expected values
- Use `assert!` to verify boolean conditions
- Doctests provide both documentation and test coverage
