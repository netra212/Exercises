+++
title = "mutex basics"
description = "Exercise for understanding Mutex basics for thread-safe shared state"
+++

## Background & Objectives

Learn how to use `Mutex<T>` to safely share mutable data between different scopes in Rust. Understand how `Mutex` provides interior mutability with exclusive access guarantees through the lock/unlock mechanism.

## Specs

Complete the TODOs in `src/main.rs` to implement mutex basics:

1. Create a `Mutex` wrapping the string "Teddy Bear" using `Mutex::new()`
2. Lock the mutex to get mutable access using `.lock().unwrap()`
3. Modify the value by dereferencing the `MutexGuard` with `*` to assign "Happy Teddy Bear"
4. Lock the mutex again in a different scope to read the modified value

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- `Mutex<T>` for thread-safe interior mutability
- `.lock().unwrap()` to acquire the mutex lock
- `MutexGuard<T>` automatically unlocks when dropped (scope ends)
- Dereferencing `MutexGuard` with `*` to access and modify the wrapped value
- Mutex ensures only one scope can access the data at a time
