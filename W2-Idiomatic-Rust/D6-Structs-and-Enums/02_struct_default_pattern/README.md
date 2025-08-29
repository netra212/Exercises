+++
title = "Struct Default Pattern"
description = "Learn how to use the Default trait with structs"
+++


## Background & Objectives

Learn how to use the Default trait with structs to create instances with sensible default values and how to use struct update syntax to create partial instances.

## Specs

Complete the TODOs in `src/main.rs` to implement functions that work with the Default trait:

1. `create_default_song`: Create a Song using the Default trait
2. `create_partial_song`: Create a Song with custom title and duration, but default other fields using struct update syntax
3. `reset_song_stats`: Reset plays_count to default while keeping other fields
4. `validate_song_data`: Return true if song has non-default title and duration > 0

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Using the `#[derive(Default)]` attribute to automatically implement Default
- Struct update syntax with `..Default::default()`
- Selectively resetting fields to default values