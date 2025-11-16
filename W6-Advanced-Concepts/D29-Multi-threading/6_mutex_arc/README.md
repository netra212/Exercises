+++
title = "Mutex Arc Printer"
description = "Exercise for using Mutex and Arc to share data safely between threads"
+++

## Background & Objectives

Learn how to use `Arc` (Atomic Reference Counting) and `Mutex` (Mutual Exclusion) to safely share and modify data across multiple threads. Understand why both are needed: `Arc` for shared ownership and `Mutex` for safe mutation using a network printer scenario.

## Specs

Complete the TODOs in `src/main.rs` to implement thread-safe shared state:

1. `Arc::new(Mutex::new())`: Wrap shared printer data in both Arc and Mutex
2. `Arc::clone()`: Clone the Arc to share ownership with each print job thread
3. `.lock().unwrap()`: Acquire the mutex lock to access the shared printer
4. Modify shared state: Use dereference operator to modify the locked printer settings

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- `Arc<T>` provides thread-safe reference counting for shared ownership
- `Mutex<T>` ensures only one thread can access data at a time
- `Arc::clone()` creates a new reference, not a deep copy of the data
- `.lock()` blocks until the mutex is available
- The lock is automatically released when the guard goes out of scope
- Both Arc and Mutex have small runtime overhead but provide safety guarantees
