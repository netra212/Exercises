+++
title = "Day 5 - Iterators"
description = "Master Rust's iterator system, method chaining, and functional programming patterns for efficient data processing."
+++


# Day 5 - Iterators

Discover the power of Rust's iterator system and functional programming patterns for elegant and efficient data processing.

## Learning Objectives

- Understand iterator concepts and the `Iterator` trait
- Learn iterator adaptors: `map()`, `filter()`, `fold()`, `zip()`
- Master method chaining for functional programming
- Work with iterator consumers and lazy evaluation
- Practice with ranges and custom iterators
- Understand iterator performance and zero-cost abstractions

## Exercises

### Core Exercises
- **01_iter_next** - Basic iterator creation and manual iteration
- **02_iter_chain** - Chaining multiple iterators together
- **03_iter_map** - Transforming data with the `map()` method
- **03_various_methods** - Exploring different iterator methods
- **04_exhaust_iterator_TTB_369_👉** - Understanding iterator consumption
- **04_iter_fold** - Reducing collections with `fold()`
- **06_iter_zip** - Combining iterators with `zip()`
- **08_range_👉** - Working with ranges and numeric sequences

### Optional Exercises
- **Optional_01_array_to_hashmap** - Converting arrays to hash maps
- **Optional_01_iter_extend** - Extending collections with iterators
- **Optional_02_custom_map** - Creating custom mapping functions
- **Optional_03_palindrome** - String processing with iterators
- **Optional_04_anagrams** - Text analysis using iterator methods
- **Optional_05_splitter** - Custom string splitting with iterators
- **Optional_iterate_String_chars_bytes_375_👉** - Character and byte iteration
- **Optional_iterate_on_hashmap_374_👉** - HashMap iteration patterns

## Key Concepts

- **Iterator Trait**: `next()` method and iterator protocol
- **Lazy Evaluation**: Iterators do nothing until consumed
- **Iterator Adaptors**: `map()`, `filter()`, `enumerate()`, `zip()`
- **Iterator Consumers**: `collect()`, `fold()`, `reduce()`, `for_each()`
- **Method Chaining**: Combining multiple operations fluently
- **Closures**: Anonymous functions used with iterators
- **Zero-Cost Abstractions**: Iterator performance equals manual loops
- **Ranges**: `0..10`, `0..=10` for numeric sequences

## Resources

- [Rust Book - Processing a Series of Items with Iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html)
- [Rust Book - Improving Our I/O Project](https://doc.rust-lang.org/book/ch13-03-improving-our-io-project.html)
- [Rust Iterator Documentation](https://doc.rust-lang.org/std/iter/trait.Iterator.html)