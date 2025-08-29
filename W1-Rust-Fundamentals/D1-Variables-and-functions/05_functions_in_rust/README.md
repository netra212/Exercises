+++
title = "05 Functions in Rust"
description = "Learn how to define and use functions in Rust."
+++


## Background & Objectives

Learn the fundamentals of function definition and usage in Rust, including explicit and implicit return statements.

## Specs

### Understanding Functions

Open `src/main.rs` and complete the TODOs to understand:

- How to define functions with parameters and return types
- Explicit return using the `return` keyword
- Idiomatic Rust return (last expression without semicolon)
- Functions that return the unit type `()`

### Complete the TODOs

1. **TODO 1**: Create `calculate_area_explicit` function with explicit return using `return` keyword
2. **TODO 2**: Create `calculate_perimeter_idiomatic` function with idiomatic Rust return (no semicolon)
3. **TODO 3**: Create `display_welcome` function that returns unit type `()`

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

- **Function Signature**: `fn name(param: type) -> return_type`
- **Explicit Return**: Use `return` keyword to return values early or explicitly
- **Idiomatic Return**: Last expression without semicolon becomes the return value
- **Unit Type `()`**: Functions without explicit return type return the empty tuple