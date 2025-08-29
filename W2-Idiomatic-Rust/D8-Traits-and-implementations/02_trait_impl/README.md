+++
title = "Trait Animals"
description = "Creating and implementing custom traits for different types"
+++


## Background & Objectives

This exercise teaches you how to define custom traits and implement them for different struct types, enabling shared behavior across different types.

## Specs

Complete the TODOs in `src/main.rs` to define and implement the Playable trait:

1. Define a trait called Playable with methods: play(), get_duration(), and get_info()
2. Implement the Playable trait for VideoFile
3. Implement the Playable trait for AudioFile
4. Create a new VideoFile instance
5. Create a new AudioFile instance
6. Use trait object to play any type that implements Playable
7. Calculate total duration of all media files using trait methods

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Defining custom traits with method signatures
- Implementing traits for different struct types
- Trait objects and dynamic dispatch