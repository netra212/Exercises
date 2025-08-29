+++
title = "04 Scopes and Blocks"
description = "Learn about variable scopes and code blocks in Rust."
+++


## Background & Objectives

Learn how variable scopes work in Rust and understand how variables are accessible within different code blocks.

## Specs

### Understanding Variable Scopes

Open `src/main.rs` and complete the TODOs to understand:

- How variables have scope limited to their containing block
- How variables can be shadowed within inner scopes
- How variables become inaccessible when they go out of scope

### Complete the TODOs

1. **TODO 1**: Create a `temperature` variable in the outer scope
2. **TODO 2**: Create a `humidity` variable inside the inner block
3. **TODO 3**: Shadow the `temperature` variable with a different value inside the block

Notice how:
- The `temperature` variable exists in both scopes but has different values
- The `humidity` variable only exists inside the inner block
- After the block ends, only the outer `temperature` is accessible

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

- Variables have **scope limited** to their containing block `{}`
- Variables can be **shadowed** within inner scopes
- Variables become **inaccessible** when they go out of scope
- Inner blocks can access variables from outer scopes
