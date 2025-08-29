+++
title = "Generic Lifetimes in Functions"
description = "Using generic lifetime parameters in function signatures"
+++

## Background & Objectives

This exercise teaches you how to use generic lifetime parameters (like `'a`) in function signatures to express relationships between input and output lifetimes.

## Specs

Complete the TODOs in `src/main.rs` to implement functions with generic lifetime parameters:

1. Return a reference to the shorter string using lifetime parameters for multiple inputs
2. Return one of the two strings based on a condition with proper lifetime annotations

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Generic lifetime syntax with `'a` notation
- Expressing lifetime relationships in function signatures
- How multiple inputs can share the same lifetime parameter
- Conditional returns with lifetime annotations