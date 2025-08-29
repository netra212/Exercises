+++
title = "Lifetime for Variables"
description = "Understanding variable lifetimes and scope in Rust"
+++

## Background & Objectives

This exercise introduces the concept of lifetimes, showing how Rust tracks how long references are valid relative to their referents.

## Specs

Complete the TODOs in `src/main.rs` to implement functions with proper lifetime handling:

1. Return a reference to the longest word in the vector using iterator methods
2. Return a reference to the maximum value in the slice that lives as long as the input
3. Safely get the first element without creating dangling references by returning owned data

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Variable lifetimes and scope boundaries
- Why references cannot outlive their referents
- How to return references that live as long as the input
- Avoiding dangling references by returning owned data