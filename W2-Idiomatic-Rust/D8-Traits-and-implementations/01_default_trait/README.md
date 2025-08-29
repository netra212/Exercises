+++
title = "Default Trait"
description = "Understanding and implementing the Default trait"
+++


## Background & Objectives

This exercise teaches you about the Default trait and how to manually implement it for your custom types to provide sensible default values.

## Specs

Complete the TODOs in `src/main.rs` to implement the Default trait for the GameConfig struct:

1. Implement Default trait for GameConfig
2. Create a default game configuration using the Default trait
3. Create a game config with custom player name but default everything else
4. Create a hard difficulty config with high graphics and custom settings
5. Reset an existing config back to default values

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Manually implementing the Default trait
- Creating default instances of custom types
- Using struct update syntax with Default trait