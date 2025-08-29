+++
title = "04 Iter Fold"
description = "Learn how to use the fold() method for iterator reduction."
+++


## Background & Objectives

Learn how to use the `fold()` method to reduce iterator elements to a single value using an accumulator.

## Specs

Complete the TODOs in `src/main.rs` to properly implement the fold operation for summing celestial body distances:

1. Replace `999u32` with the correct initial value for summing distances
2. Replace `"wrong_param"` with the correct accumulator parameter name
3. Replace `"element"` with the correct element parameter name
4. Replace `.0` with the correct tuple index to access the distance value

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Fold reduces a collection to a single value using an accumulator function
- The first parameter is the initial value for the accumulator
- The closure takes two parameters: accumulator and current element
- For tuples, use `.0`, `.1`, etc. to access specific elements
- Useful for aggregation operations like sums, products, and custom reductions