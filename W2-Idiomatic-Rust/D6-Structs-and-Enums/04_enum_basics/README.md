+++
title = "Enum Directions"
description = "Introduction to enums and pattern matching in Rust"
+++


## Background & Objectives

Learn the fundamentals of enums in Rust and how to use pattern matching with the `match` statement to handle different enum variants.

## Specs

Complete the TODOs in `src/main.rs` to implement functions that work with the `OrderStatus` enum:

1. `process_order_status`: Use pattern matching to return appropriate status messages for each variant
2. `categorize_status_type`: Group statuses into categories - "active" for Pending/Processing, "in_transit" for Shipped, "complete" for Delivered
3. `check_status_transition`: Return true if the status transition is valid (only forward transitions: Pending->Processing->Shipped->Delivered)
4. `count_orders_by_status`: Count how many orders are in each status and return a tuple (pending_count, processing_count, shipped_count, delivered_count)

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Enum definition with multiple variants
- Pattern matching with `match` expressions
- Matching on enum references
- Iterating and matching on collections of enums