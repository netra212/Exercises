+++
title = "Day 3 - Ownership, Stack & Heap"
description = "Master Rust's ownership system, borrowing, references, and memory management concepts."
+++


# Day 3 - Ownership, Stack & Heap

Understand Rust's unique ownership system, memory management, and the distinction between stack and heap allocation.

## Learning Objectives

- Master Rust's ownership rules and concepts
- Understand borrowing and references (`&` and `&mut`)
- Learn the difference between stack and heap memory
- Work with `String` vs `&str` types
- Understand `Clone` vs `Copy` traits
- Practice with mutable and immutable borrows

## Exercises

### Core Exercises
- **01_ownership_basics** - Fundamental ownership transfer concepts
- **01_ownership_complex** - Advanced ownership scenarios
- **02_String_and_str_slice** - String types and string slices
- **03_clone_and_copy** - Understanding Clone and Copy traits
- **04_game_of_thrones** - Ownership with themed examples
- **05_mut_immut_borrows** - Mutable and immutable borrowing

### Optional Exercises
- **Optional_01_pointers_basics** - Basic pointer concepts
- **Optional_02_restaurant_analogy** - Real-world ownership analogies
- **Optional_03_deep_shallow_copy** - Memory copying strategies
- **Optional_String_advanced** - Advanced String operations
- **Optional_String_emojis** - Unicode and emoji handling
- **Optional_String_methods** - String manipulation methods
- **Optional_boxed_data** - Heap allocation with Box
- **Optional_death_note_immut_borrow** - Immutable borrowing examples
- **Optional_horcrux_lifetimes** - Introduction to lifetimes
- **Optional_ownership_the_hobbit** - Themed ownership scenarios

## Key Concepts

- **Ownership Rules**: Each value has exactly one owner, ownership can be moved
- **Borrowing**: Creating references without taking ownership (`&T`, `&mut T`)
- **Stack vs Heap**: Stack for known-size data, heap for dynamic allocation
- **String Types**: `String` (owned) vs `&str` (borrowed string slice)
- **Clone**: Explicit deep copying of heap data
- **Copy**: Implicit copying for stack-only data types
- **Move Semantics**: Automatic transfer of ownership

## Resources

- [Rust Book - Understanding Ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)
- [Rust Book - References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
- [Rust Book - The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html)