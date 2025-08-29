+++
title = "cancellation"
description = "Exercise for async task cancellation in Tokio"
+++

## Background & Objectives

Learn how to manage long-running asynchronous tasks in Rust using Tokio's task spawning and cancellation mechanisms. Understand how to properly handle task cancellation and check cancellation status.

## Specs

Complete the TODOs in `src/main.rs` to implement task cancellation:

1. **Spawn a task**: Use `tokio::spawn()` to create a task handle for `long_running_task(2)`. The spawn function returns a `JoinHandle` that allows you to control the task.

2. **Cancel the task**: Call `.abort()` on the task handle to cancel the running task. This is the proper way to stop a task before it completes.

3. **Handle cancellation**: Match on the task result after awaiting it:
   - `Ok(_)` - Task completed normally (shouldn't happen in this case)
   - `Err(e) if e.is_cancelled()` - Task was successfully cancelled
   - `Err(e)` - Task failed with another error

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Spawning async tasks with `tokio::spawn()`
- Task cancellation using `JoinHandle::abort()`
- Handling `JoinError` and checking cancellation status
- Understanding task lifecycle and cleanup
- Concurrent task execution in Tokio runtime
