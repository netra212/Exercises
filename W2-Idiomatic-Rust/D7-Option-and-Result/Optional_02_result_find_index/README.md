+++
title = "Result Find Index"
description = "Using Result for search operations that might not find results"
+++


## Background & Objectives

This exercise demonstrates using Option types (actually MyOption) for search operations where the item might not be found in a list.

## Specs

Study the complete implementation in `src/main.rs` to understand:

1. How a custom `MyOption` enum is defined for representing optional values
2. How the `find_index` function searches through a slice and returns MyOption<usize>
3. How pattern matching handles both found and not-found cases in the main function

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Using Result for search operations
- Distinguishing between "not found" and error conditions