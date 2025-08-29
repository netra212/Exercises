+++
title = "03 Vector Mutations"
description = "Learn how to modify and mutate vectors in Rust."
+++


## Background & Objectives

Learn how to modify vectors by adding, removing, and updating elements using various vector methods.

## Specs

Complete the TODOs in `src/main.rs` to understand vector mutation operations:

1. **TODO 1**: Initialize a mutable vector with values `[80, 90, 75]`
2. **TODO 2**: Add the value `95` to the end of the vector using the `push` method
3. **TODO 3**: Remove and return the last element using the `pop` method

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

- Vectors must be declared as mutable (`let mut`) to modify their contents
- `push()` adds an element to the end of the vector
- `pop()` removes and returns the last element (returns `Option<T>`)
- Common mutation operations include push, pop, insert, and remove