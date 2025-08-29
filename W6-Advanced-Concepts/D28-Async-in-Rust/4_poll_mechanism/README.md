+++
title = "poll mechanism"
description = "Exercise for understanding the Future trait and Poll mechanism"
+++

## Background & Objectives

Learn how the async/await system works under the hood by implementing a custom Future. Understand the poll mechanism, the Poll enum, and how the Waker system enables efficient async execution.

## Specs

Complete the TODOs in `src/main.rs` to implement a custom Future:

1. `Output type`: Set the Future trait's Output associated type to u32
2. `Poll method signature`: Ensure poll method accepts mut self and cx parameters correctly
3. `Waker usage`: Use cx.waker().wake_by_ref() to signal that the future should be polled again when count < 3
4. `Poll logic`: Return Poll::Pending when count < 3, and Poll::Ready(self.count) when count >= 3

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Future trait and its Output associated type
- Poll enum with Pending and Ready variants
- Waker system for efficient async execution
- Pin<&mut Self> for safe self-referential structures
- How async/await desugars to poll calls
