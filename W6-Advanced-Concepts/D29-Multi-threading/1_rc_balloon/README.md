+++
title = "rc balloon"
description = "Exercise for understanding Rc (Reference Counted) smart pointers"
+++

## Background & Objectives

Learn how Rc (Reference Counted) smart pointers work in Rust for shared ownership scenarios. Understand how multiple owners can share immutable data and how Rust automatically manages memory through reference counting.

## Specs

Complete the TODOs in `src/main.rs` to implement reference counting with Rc:

1. Create an Rc instance: Wrap a "Red Balloon" string in an Rc smart pointer
2. Clone references: Use Rc::clone() to create additional references for sister and brother
3. Count references: Use Rc::strong_count() to track how many references exist
4. Drop references: Manually drop references and observe the count decrease
5. Understand immutability: Recognize that Rc only allows immutable shared access

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Rc (Reference Counted) smart pointers for shared ownership
- Rc::clone() creates new references without copying data
- Rc::strong_count() tracks the number of active references
- Immutable shared access - multiple readers, no writers
- Automatic memory cleanup when the last reference is dropped
- Rc is single-threaded (use Arc for multi-threaded scenarios)
