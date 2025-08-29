+++
title = "10 Hashsets"
description = "Learn about HashSet for storing unique values in Rust."
+++


## Background & Objectives

Learn how to work with HashSet, a collection that stores unique values without duplicates.

## Specs

Complete the TODOs in `src/main.rs` to understand HashSet operations and uniqueness guarantees:

1. **Insert correct tags**: Replace placeholder values with "beginner", "tutorial", "rust"
2. **Test duplicate insertion**: Replace "duplicate_item" with "tutorial" to see duplicate behavior
3. **Test membership checks**: Replace check placeholders with "beginner" and "advanced"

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

- HashSet automatically prevents duplicate values from being stored
- Useful for membership testing and ensuring uniqueness
- `insert()` returns `false` when trying to insert a duplicate value
- `contains()` method efficiently checks for membership