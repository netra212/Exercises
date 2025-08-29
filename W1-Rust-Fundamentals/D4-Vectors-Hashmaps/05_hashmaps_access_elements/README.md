+++
title = "09 Hashmaps Access Elements"
description = "Learn how to access and retrieve values from HashMaps."
+++


## Background & Objectives

Learn different methods for accessing HashMap values safely and handling missing keys.

## Specs

Complete the TODOs in `src/main.rs` to learn HashMap access patterns and Option handling:

1. **HashMap Type Annotation**: Fix the HashMap type to use `u32` for age values instead of `String`
2. **Insert Correct Ages**: Replace "WRONG_AGE" with the correct numeric ages (Alice: 25, Bob: 30, Carol: 28)
3. **Direct Access**: Use the correct key "Alice" to access her age with bracket notation
4. **Safe Access with get()**: Use "Bob" as the key when calling the `.get()` method
5. **Default Value Handling**: Access "Dave" with `.get()` and provide `0` as the default value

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

- Use `get()` method to safely access HashMap values returning Option types
- HashMap access patterns handle the possibility of missing keys gracefully
- Direct bracket notation `map[key]` panics if key doesn't exist
- `.unwrap_or()` provides safe fallback values for missing keys