+++
title = "02 Variable Shadowing"
description = "Learn about variable shadowing in Rust."
+++


## Background & Objectives

Variable shadowing is a powerful feature in Rust that allows you to declare a new variable with the same name as a previous variable, effectively "shadowing" the previous one.

## Specs

### Understanding Variable Shadowing

Open `src/main.rs` and complete the TODOs to practice shadowing:

1. **TODO 1**: Create a variable called `number` with an initial value
2. **TODO 2**: Shadow the `number` variable by adding to it
3. **TODO 3**: Shadow the `number` variable again by multiplying it

### Key Points

- The same variable name can be reused with different values
- Each shadowing creates a new variable that hides the previous one
- You can change the type of the variable when shadowing
- The previous variable becomes inaccessible after shadowing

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

- **Shadowing** allows reusing variable names
- Shadowed variables can have **different types**
- The previous variable becomes **inaccessible** after shadowing
- Shadowing is different from mutability (`mut`)
