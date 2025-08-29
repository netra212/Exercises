+++
title = "02 Vector Access Elements"
description = "Learn how to access and retrieve elements from vectors."
+++


## Background & Objectives

Learn different methods for accessing vector elements safely and handling potential out-of-bounds scenarios.

## Specs

Complete the TODOs in `src/main.rs` to implement proper vector element access patterns:

1. **Create the colors vector**: Replace `PLACEHOLDER1`, `PLACEHOLDER2`, `PLACEHOLDER3` with `"red"`, `"blue"`, `"green"`
2. **Fix the get() method call**: Change `colors.get(0)` to `colors.get(2)` to access the third element
3. **Update the utility function message**: Replace `"PLACEHOLDER UTILITY METHODS"` with `"\nVECTOR UTILITY METHODS"`
4. **Create the scores vector**: Replace `vec![0, 0, 0, 0, 0]` with `vec![85, 92, 78, 96, 88]`
5. **Fix the contains check**: Change `scores.contains(&0)` to `scores.contains(&78)`

## Run & Test

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Use indexing with `[]` or `get()` method for safe element access
- Rust provides bounds checking to prevent memory safety issues
- The `get()` method returns an `Option<&T>` for safe access
- Vector utility methods: `len()`, `is_empty()`, `contains()`, `clear()`