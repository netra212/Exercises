+++
title = "Guitar Band"
description = "Modeling musical instruments with traits and structs"
+++


## Background & Objectives

This exercise demonstrates how to use traits to model musical instruments and their behaviors, showing object-oriented programming concepts in Rust.

## Specs

Complete the TODOs in `src/musician.rs` to model musical instruments and behaviors:

1. Implement Guitarist struct with skill and solos fields, and implement new(), solos(), practice(), and play() methods
2. Implement Drummer struct with skill and beats fields, and implement new(), beats(), practice(), and play() methods
3. Implement Vocalist struct with skill, voice_type, and high_notes fields, and implement new(), voice_type(), set_voice_type(), change_voice_type_to_baritone(), high_notes(), practice(), and play() methods
4. Create an enum BandMember with variants for Guitar, Drums, and Vocals
5. Implement practice() for BandMember using pattern matching

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Modeling domain objects with structs
- Implementing methods for different types
- Enums with associated data
- Pattern matching on enums with mutable references