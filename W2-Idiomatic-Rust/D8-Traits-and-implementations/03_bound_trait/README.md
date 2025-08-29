+++
title = "Bound Trait"
description = "Using trait bounds in generic functions"
+++


## Background & Objectives

This exercise teaches you about trait bounds, which constrain generic types to only accept types that implement specific traits.

## Specs

Complete the TODOs in `src/main.rs` to use trait bounds in generic functions:

1. Print the item using Debug formatting and return a clone
2. Compare two items and display the result, return if they're equal
3. Print each item, clone the collection, and return the cloned collection
4. Find an item in the collection and display the search process

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Using trait bounds with generic types (`T: TraitName`)
- Constraining generic parameters to specific behaviors
- Multiple trait bounds on a single type parameter