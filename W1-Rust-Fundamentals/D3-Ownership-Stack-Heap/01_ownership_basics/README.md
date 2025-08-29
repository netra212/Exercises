+++
title = "01 Ownership Basics"
description = "Learn the fundamentals of ownership in Rust."
+++


## Background & Objectives

Learn the core concepts of Rust's ownership system, including how ownership is transferred between variables and functions.

## Specs

Complete the TODOs in `src/main.rs` to learn about ownership transfer, moves, and the difference between Copy and non-Copy types:

- Understanding ownership transfer with String types
- Working with Copy types like integers
- Using function parameters correctly

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Ownership is transferred when values are moved to functions or variables
- Copy types like integers are copied, while owned types like String are moved