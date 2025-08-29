+++
title = "struct basics"
description = "Exercise for struct basics"
+++

## Background & Objectives

Learn the fundamental concepts of structs in Rust, including how to define them, create instances, access and modify fields, and work with struct data.

## Specs

Complete the TODOs in `src/main.rs` to implement functions that work with the `Movie` struct:

1. `create_movie`: Create a Movie struct instance with the given parameters
2. `update_movie_year`: Update the year field of a movie
3. `format_movie_display`: Create a formatted string showing movie information in the format "Title (Year) - Directed by Director"
4. `compare_movies`: Return true if both movies have the same title and director

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Struct definition and instantiation
- Accessing struct fields
- Mutable references to modify struct fields
- String formatting with struct data