+++
title = "Rc Document Struct"
description = "Exercise for understanding reference counting with Rc and struct ownership"
+++

## Background & Objectives

Learn how to use `Rc<T>` (Reference Counting) in Rust to enable multiple ownership of data. Understand how `Rc::clone()` creates new references without deep copying, and how `Rc::strong_count()` tracks the number of active references. This is essential for scenarios where data needs to be shared across multiple parts of your code without transferring ownership.

## Specs

Complete the TODOs in `src/main.rs` to implement reference counting with Rc:

1. Create a `Document` struct with a `title` field of type `String`
2. Use `Rc::new()` to wrap the `Document` struct for shared ownership
3. Use `Rc::clone()` to create additional references to the same document
4. Use `Rc::strong_count()` to track how many references exist

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- `Rc<T>` enables multiple ownership of heap-allocated data
- `Rc::new()` creates the first reference-counted pointer
- `Rc::clone()` creates a new reference (incrementing the reference count)
- `Rc::strong_count()` returns the number of active references
- When the last `Rc` goes out of scope, the data is automatically cleaned up
- `Rc` is for single-threaded scenarios only (use `Arc` for multi-threading)
