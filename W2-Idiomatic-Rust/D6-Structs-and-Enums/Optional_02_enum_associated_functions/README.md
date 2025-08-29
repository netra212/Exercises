+++
title = "Enum Associated Functions"
description = "Working with associated functions on enums"
+++


## Background & Objectives

Learn how to implement associated functions on enums to add behavior and encapsulate logic related to enum variants. This demonstrates how enums can have methods just like structs.

## Specs

This is a demonstration exercise with no TODOs. Run the program to see how:

1. Enums can have associated functions defined in `impl` blocks
2. The `handle` method uses pattern matching to process different enum variants
3. Enum variants can carry associated data (structs, strings, integers)
4. Methods can be called on enum instances to perform actions based on their variant

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Implementing associated functions on enums with `impl` blocks
- Using pattern matching within enum methods
- Enum variants with associated data (structs, tuples, primitives)
- Calling methods on enum instances with the `.` syntax