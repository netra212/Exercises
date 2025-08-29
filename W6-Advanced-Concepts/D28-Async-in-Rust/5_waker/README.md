+++
title = "waker"
description = "Exercise for understanding Waker in async Rust"
+++

## Background & Objectives

Learn how to implement the Future trait manually and understand how the Waker mechanism works in async Rust. The Waker is a crucial component that allows the async runtime to know when to poll a future again.

## Specs

Complete the TODOs in `src/main.rs` to implement a custom Future with waker usage:

1. `CountFuture` struct: Already defined with a count field of type u32
2. `Future::poll` implementation: Implement the poll method that:
   - Increments the count field on each poll
   - Prints the poll number and count
   - Returns Poll::Pending for the first two polls (count < 3)
   - Uses cx.waker().wake_by_ref() to schedule the next poll
   - Returns Poll::Ready("Done!".to_string()) on the third poll
3. `Waker usage`: Use the waker from the context to tell the runtime to poll again when not ready

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Manual Future implementation
- The Future trait and its poll method
- Pin and Context in async Rust
- Waker mechanism for scheduling polls
- Poll::Pending vs Poll::Ready
- How async runtimes coordinate with futures
