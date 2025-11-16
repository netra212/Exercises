+++
title = "error struct"
description = "Exercise for custom error types with Result"
+++

## Background & Objectives

Learn how to create custom error types in Rust using enums and implement the Display trait to provide meaningful error messages. Understand how to use Result types to handle different error scenarios.

## Specs

Complete the TODOs in `src/main.rs` to implement custom error handling:

1. `OrderError` enum: Define an enum with three variants - OutOfStock, InvalidQuantity, and PaymentFailed
2. `Display` implementation: Implement the Display trait for OrderError to provide user-friendly error messages
3. `place_order` function: Implement a function that returns Result<String, OrderError> and handles different order scenarios:
   - Return Err(OrderError::OutOfStock) if item contains "soldout"
   - Return Err(OrderError::InvalidQuantity) if item contains "qty0"
   - Return Err(OrderError::PaymentFailed) if item contains "nopay"
   - Return Ok("Order placed!".to_string()) for valid orders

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
