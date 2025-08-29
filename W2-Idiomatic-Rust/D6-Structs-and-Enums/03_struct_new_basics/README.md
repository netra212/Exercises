+++
title = "struct new basics"
description = "Exercise for struct new basics"
+++

## Background & Objectives

Learn how to use associated functions (constructors) with structs in Rust, following the common `new` pattern for creating struct instances.

## Specs

Complete the TODOs in `src/main.rs` to implement functions that work with the `Podcast` struct constructor:

1. `build_podcast`: Use the Podcast::new() constructor to create a new podcast
2. `create_episode_batch`: Create multiple podcast episodes using the constructor, numbered from start_episode to start_episode + count - 1
3. `validate_podcast_data`: Return true if podcast has non-empty title, host, and episode_number > 0
4. `clone_podcast_series`: Create new podcasts with same title and host but different episode numbers from the provided array

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Associated functions and the `new` constructor pattern
- Using `::` syntax to call associated functions
- Creating multiple instances with loops
- Reusing struct data across instances