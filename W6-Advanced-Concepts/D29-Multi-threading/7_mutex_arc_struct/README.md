+++
title = "Mutex Arc Audit Log"
description = "Exercise for using Arc and Mutex to share mutable state across threads"
+++

## Background & Objectives

Learn how to safely share and mutate data across multiple threads using `Arc` (Atomic Reference Counting) and `Mutex` (Mutual Exclusion). Understand why both are needed and how they work together to provide thread-safe shared mutable state using a system audit logging scenario.

## Specs

Complete the TODOs in `src/main.rs` to implement thread-safe shared state:

1. Wrap the `AuditLog` struct in `Arc<Mutex<>>` to enable safe sharing across threads
2. Use `Arc::clone()` to create references for each service thread
3. Use `.lock().unwrap()` to access and modify the shared audit log

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- `Arc<T>` for shared ownership across threads (atomic reference counting)
- `Mutex<T>` for safe mutable access (mutual exclusion)
- Why you need both: Arc for sharing, Mutex for mutating
- The difference between `Arc::clone()` and `.clone()`
- Automatic lock release when guard goes out of scope
- Thread synchronization and data races prevention
