+++
title = "01 Iter Next"
description = "Learn the basics of iterators and the next() method in Rust."
+++


## Background & Objectives

Learn how to create iterators and use the fundamental `next()` method to manually advance through collections.

## Specs

Complete the TODOs in `src/main.rs`:

1. Replace the placeholder planets in the `PLANETS` array with actual planet names: Mercury, Venus, Earth, Mars, Jupiter
2. Verify that the iterator creation and `.next()` method calls work correctly
3. Make sure the while loop uses `.next()` to consume remaining elements

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Iterators provide a way to traverse collections one element at a time
- The `next()` method advances the iterator and returns `Option<T>`
- Each call to `next()` advances the iterator to the next element
- When the iterator is exhausted, `next()` returns `None`