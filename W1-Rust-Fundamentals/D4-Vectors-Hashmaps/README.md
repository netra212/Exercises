+++
title = "Day 4 - Vectors & HashMaps"
description = "Learn dynamic arrays (Vec), hash tables (HashMap), hash sets (HashSet), and essential data structures in Rust."
+++


# Day 4 - Vectors & HashMaps

Master Rust's most commonly used collection types: vectors for dynamic arrays and hash-based data structures for key-value storage.

## Learning Objectives

- Understand and work with dynamic vectors (`Vec<T>`)
- Learn vector operations: creation, access, mutation, and iteration
- Master hash maps (`HashMap<K, V>`) for key-value storage
- Work with hash sets (`HashSet<T>`) for unique collections
- Understand ownership implications with collections
- Practice common collection patterns and methods

## Exercises

### Core Exercises
- **01_vector_intro** - Creating and initializing vectors
- **02_vector_access_elements** - Accessing vector elements safely
- **03_vector_mutations** - Adding, removing, and modifying vector elements
- **08_hashmaps_basics** - Creating and manipulating hash maps
- **09_hashmaps_access_elements** - Accessing and updating hash map values
- **10_hashsets** - Working with hash sets for unique collections

### Optional Exercises
- **Optional_vector_capacity_220** - Understanding vector capacity and performance
- **Optional_vector_iteration** - Different ways to iterate over vectors
- **Optional_👉_hasmap_ownership_263** - Ownership patterns with hash maps

## Key Concepts

- **Vectors**: Dynamic arrays that can grow and shrink at runtime
- **Vector Methods**: `push()`, `pop()`, `insert()`, `remove()`, `len()`
- **Safe Access**: Using `get()` method vs direct indexing `[]`
- **HashMap**: Key-value storage with O(1) average lookup time
- **HashMap Methods**: `insert()`, `get()`, `remove()`, `entry()`, `or_insert()`
- **HashSet**: Collection of unique values with fast lookup
- **Ownership**: How collections handle owned vs borrowed data

## Resources

- [Rust Book - Storing Lists of Data with Vectors](https://doc.rust-lang.org/book/ch08-01-vectors.html)
- [Rust Book - Storing Keys with Associated Values in Hash Maps](https://doc.rust-lang.org/book/ch08-03-hash-maps.html)
- [Rust Collections Documentation](https://doc.rust-lang.org/std/collections/index.html)