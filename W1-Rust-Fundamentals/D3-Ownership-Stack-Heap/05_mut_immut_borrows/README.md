+++
title = "05 Mut Immut Borrows"
description = "Learn about mutable and immutable borrowing in Rust."
+++


## Background & Objectives

Learn the differences between mutable and immutable borrowing and understand Rust's borrowing rules.

## Specs

Complete the TODOs in `src/main.rs` to learn about borrowing rules and how they prevent data races:

- Understanding multiple immutable borrows
- Working with mutable borrowing and exclusive access
- Managing borrow scope and lifetime rules

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Immutable borrows allow multiple read-only references
- Mutable borrows provide exclusive write access with strict borrowing rules