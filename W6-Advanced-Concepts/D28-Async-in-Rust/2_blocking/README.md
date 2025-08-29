+++
title = "Blocking vs Non-Blocking"
description = "Exercise for understanding blocking vs non-blocking code in Rust"
+++

## Background & Objectives

Learn the fundamental difference between blocking and non-blocking code in asynchronous Rust. Understand how blocking operations freeze the entire thread, while non-blocking operations allow other tasks to run concurrently.

## Specs

Complete the TODOs in `src/main.rs` to implement and compare blocking vs non-blocking behavior:

1. `blocking_task` function: Implement a blocking task that uses `std::thread::sleep` to simulate a 2-second blocking operation
2. `non_blocking_task` function: Implement an async non-blocking task that uses `tokio::time::sleep` to simulate a 2-second wait
3. Main function (blocking section): Run three blocking tasks sequentially and measure total execution time
4. Main function (non-blocking section): Run three non-blocking tasks concurrently using `tokio::join!` and measure total execution time

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- **Blocking code**: Uses `std::thread::sleep` which freezes the entire thread
- **Non-blocking code**: Uses `tokio::time::sleep().await` which yields control back to the runtime
- **Sequential execution**: Blocking tasks run one after another (total time = sum of all tasks)
- **Concurrent execution**: Non-blocking tasks run simultaneously (total time ≈ longest task)
- **tokio::join!**: Macro for running multiple async tasks concurrently
