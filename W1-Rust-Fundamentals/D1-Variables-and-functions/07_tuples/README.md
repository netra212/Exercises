+++
title = "07 Tuples"
description = "Learn about tuples in Rust and how to work with them."
+++


## Background & Objectives

Learn how to create and work with tuples in Rust, including element access and destructuring.

## Specs

### Understanding Tuples

Open `src/main.rs` and complete the TODO to practice working with tuples.

**TODO**: Create a tuple called `game_stats` with player name, score, and accuracy values

The program will then demonstrate:
- How to access tuple elements using dot notation (`.0`, `.1`, `.2`)
- How to destructure a tuple into separate variables

### Key Points

- Tuples can hold **multiple values of different types**
- Tuples have a **fixed size** determined at creation
- Elements are accessed using **dot notation** with zero-based indexing
- Tuples can be **destructured** to extract values into separate variables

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

- **Tuples**: Fixed-size collections that can hold different types `(type1, type2, type3)`
- **Dot Notation**: Access elements with `.0`, `.1`, `.2` (zero-based indexing)
- **Destructuring**: Extract values into variables `let (var1, var2, var3) = tuple`
- **Mixed Types**: Tuples can contain different data types in a single structure
