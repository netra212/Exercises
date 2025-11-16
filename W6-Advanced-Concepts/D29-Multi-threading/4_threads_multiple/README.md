+++
title = "threads film production"
description = "Exercise demonstrating multi-threading with a film production analogy"
+++

## Background & Objectives

Learn how to use threads in Rust to execute tasks in parallel. This exercise demonstrates the performance benefits of multi-threading by comparing sequential execution (one editor) versus parallel execution (post-production team) in a film production scenario.

## Specs

Complete the TODOs in `src/main.rs` to implement multi-threaded post-production:

1. `single_editor` function: Implement sequential execution where one editor does all post-production tasks one by one, measuring the total time
2. `production_team` function: Implement parallel execution using `thread::spawn` to have multiple team members work simultaneously, measuring the total time
3. `edit_*` functions: Implement the three post-production functions (edit_scene, add_sound_effects, color_grade) that simulate work time with `thread::sleep`

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Creating threads with `thread::spawn`
- Joining threads with `.join()`
- Thread safety and ownership
- Parallel execution vs sequential execution
- Performance measurement with `Instant` and `Duration`
- Real-world analogy for understanding concurrency benefits
