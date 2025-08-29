+++
title = "08 Hashmaps Basics"
description = "Learn the fundamentals of HashMap in Rust."
+++


## Background & Objectives

Learn how to create and work with HashMaps, Rust's key-value storage data structure.

## Specs

Complete the TODOs in `src/main.rs` to learn HashMap operations:

1. **Insert fruits with quantities**: Replace placeholder fruits and quantities with:
   - "apples" with quantity 50
   - "bananas" with quantity 30
   - "oranges" with quantity 25

2. **Remove bananas**: Replace the placeholder to remove "bananas" from inventory

3. **Update oranges**: Replace the placeholder to update "oranges" quantity to 40

4. **Add grapes with entry().or_insert()**: Replace the placeholder to add "grapes" with quantity 15

## Run & Test

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- HashMap stores key-value pairs with fast lookup based on hash values
- Use `HashMap::new()` to create and `insert()` to add key-value pairs
- Use `remove()` to delete entries and `entry().or_insert()` for conditional insertion