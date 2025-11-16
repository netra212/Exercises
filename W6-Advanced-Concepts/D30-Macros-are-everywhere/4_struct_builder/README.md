+++
title = "server config"
description = "Exercise for creating a macro that builds server configuration structs"
+++

## Background & Objectives

Learn how to create a powerful declarative macro that dynamically generates struct definitions for server configuration. This exercise demonstrates how macros can be used to build custom data structures based on the input provided at compile time, showcasing the power of Rust's macro system for code generation.

## Specs

Complete the TODOs in `src/main.rs` to implement the `server_config!` macro:

1. Define the struct body: Use macro repetition to create struct fields from the key-value pairs
2. Initialize struct fields: Use macro repetition to populate the struct with the provided server configuration values

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Declarative macros with `macro_rules!`
- Macro repetition patterns with `$($...)*`
- Dynamic struct generation at compile time
- Token parsing with `$key:ident` and `$value:expr`
- Using `#[derive(Debug)]` for generated structs
- Converting values to String with `.to_string()`
