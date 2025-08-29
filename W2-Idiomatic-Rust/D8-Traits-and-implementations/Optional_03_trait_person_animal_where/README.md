+++
title = "Trait Person Animal Where"
description = "Complex trait bounds with where clauses for multiple types"
+++


## Background & Objectives

This exercise demonstrates complex trait bounds using where clauses with multiple traits and types, showing advanced generic programming patterns.

## Specs

Complete the TODOs in `src/main.rs` to create a system with complex trait relationships:

1. Create a Person struct with two generic type parameters using where clause constraints
2. Define empty structs for Dog, Cat, Bear, and Tiger
3. Define an Animal trait with a default make_sound method
4. Define marker traits NotDangerous and Dangerous
5. Implement Animal trait for Dog, Cat, Bear, and Tiger with specific sounds
6. Implement NotDangerous marker trait for Dog and Cat
7. Implement Dangerous marker trait for Bear and Tiger

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Complex where clauses with multiple trait bounds
- Managing trait relationships for different types
- Marker traits for compile-time type safety
- Generic structs with trait bounds