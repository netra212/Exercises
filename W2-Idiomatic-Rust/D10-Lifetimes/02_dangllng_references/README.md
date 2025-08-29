+++
title = "Dangling References"
description = "Understanding and preventing dangling reference errors"
+++

## Background & Objectives

This exercise demonstrates dangling reference scenarios and how Rust's borrow checker prevents these memory safety issues at compile time.

## Specs

Complete the TODOs in `src/main.rs` to avoid dangling references:

1. Extract data safely without creating dangling references by returning owned data
2. Combine strings safely without creating references to dropped data
3. Get a value that won't create dangling references by returning owned data instead of borrowed data

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Identifying dangling reference patterns
- How Rust's borrow checker prevents use-after-free errors
- When to return owned data vs references
- Avoiding references to data that will be dropped