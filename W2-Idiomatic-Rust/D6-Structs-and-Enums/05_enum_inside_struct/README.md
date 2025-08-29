+++
title = "Enum Inside Struct"
description = "Using enums as fields within structs"
+++


## Background & Objectives

Learn how to compose more complex data structures by using enums as fields within structs and implementing functions that work with these composite types.

## Specs

Complete the TODOs in `src/main.rs` to implement functions that work with the `Order` struct containing an `OrderStatus` enum:

1. `create_order_with_status`: Create an Order struct containing the given status enum
2. `update_order_status`: Update the status field of the order
3. `filter_orders_by_status`: Return order IDs that match the target status
4. `batch_process_orders`: Move all Pending orders to Processing and return count of updated orders

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Embedding enums as struct fields
- Modifying enum fields in structs
- Pattern matching on enum variants within struct collections
- Filtering and transforming collections with composite types