+++
title = "06 Arrays"
description = "Learn about arrays in Rust and how to access their elements."
+++


## Background & Objectives

Learn how to work with arrays in Rust, including creation, indexing, and basic operations.

## Specs

### Understanding Arrays

Open `src/main.rs` and complete the TODO to practice working with arrays.

**TODO**: Create an array called `cities` with 3 city names

The program will then demonstrate:
- How to access array elements using zero-based indexing
- How to use the `.len()` method to get the array size

### Key Points

- Arrays have a **fixed size** determined at compile time
- Arrays are stored on the **stack** for fast access
- Elements are accessed using **square brackets** with zero-based indexing
- All elements must be the **same type**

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

- **Arrays**: Fixed-size collections stored on the stack `[T; N]`
- **Indexing**: Access elements with square brackets `array[0]`, `array[1]`, etc.
- **Zero-based**: First element is at index 0, second at index 1, etc.
- **Methods**: Use `.len()` to get the number of elements in the array
