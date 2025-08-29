+++
title = "03 Clone and Copy"
description = "Learn about Clone and Copy traits in Rust."
+++


## Background & Objectives

Learn the differences between Clone and Copy traits, and understand when each mechanism is used for duplicating data.

## Specs

Complete the TODOs in `src/main.rs` to learn about deep copying with clone() vs shallow copying with Copy trait:

- Understanding the Clone trait and deep copying
- Working with Copy types and automatic copying
- Observing memory addresses and heap allocation

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Clone creates a deep copy of heap-allocated data
- Copy enables automatic shallow copying for stack-allocated types