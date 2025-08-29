+++
title = "02 String and str slice"
description = "Learn the differences between String and &str in Rust."
+++


## Background & Objectives

Understand the fundamental differences between owned String types and borrowed string slices (&str) in Rust.

## Specs

Complete the TODOs in `src/main.rs` to learn about String vs &str, their conversions, and usage patterns:

- Working with string literals (&str)
- Creating and modifying String types
- Converting between String and &str types

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- String is owned and mutable, stored on the heap
- &str is a borrowed string slice, typically immutable and efficient