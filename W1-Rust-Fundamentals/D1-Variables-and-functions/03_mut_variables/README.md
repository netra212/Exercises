+++
title = "03 Mutable Variables"
description = "Learn about mutable variables in Rust."
+++


## Background & Objectives

Learn how to create and modify mutable variables in Rust. This exercise demonstrates the difference between immutable and mutable variables using a plant growth example.

## Specs

### Understanding Mutable Variables

Open `src/main.rs` and complete the TODOs to understand mutability:

1. **TODO 1**: Create a `plant_type` variable with a plant name
2. **TODO 2**: Create a mutable `height_cm` variable with an initial height
3. **TODO 3**: Use a compound assignment operator to increase the plant's height

### Key Points

- Variables are immutable by default in Rust
- Use the `mut` keyword to make variables mutable
- Mutable variables can be modified after declaration
- Compound assignment operators (like `+=`) provide a concise way to update mutable variables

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

- Variables are **immutable by default** in Rust for safety
- Use `mut` keyword to make variables **mutable** and allow modifications
- **Compound assignment operators** (`+=`, `-=`, `*=`, `/=`) update mutable variables concisely
- Mutable variables help track state changes over time
