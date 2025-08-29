+++
title = "error struct"
description = "Exercise for custom error types with Result"
+++

## Background & Objectives

Learn how to create custom error types in Rust using enums and implement the Display trait to provide meaningful error messages. Understand how to use Result types to handle different error scenarios.

## Specs

Complete the TODOs in `src/main.rs` to implement custom error handling:

1. `NetworkError` enum: Define an enum with three variants - Timeout, ConnectionRefused, and InvalidUrl
2. `Display` implementation: Implement the Display trait for NetworkError to provide user-friendly error messages
3. `connect` function: Implement a function that returns Result<String, NetworkError> and handles different URL scenarios:
   - Return InvalidUrl error if URL doesn't start with "http"
   - Return Timeout error if URL contains "slow"
   - Return ConnectionRefused error if URL contains "blocked"
   - Return Ok with "Connected!" message for valid URLs

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Custom error types using enums
- Implementing the Display trait for custom types
- Using Result type for error handling
- Pattern matching on error variants
- Error propagation with the ? operator
