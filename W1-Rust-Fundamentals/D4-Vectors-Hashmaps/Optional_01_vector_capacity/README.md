+++
title = "Optional Vector Capacity"
description = "See how vectors grow automatically!"
+++


## Background & Objectives

Understand the difference between **length** (how many items) and **capacity** (how much space) in vectors.

## Specs

Complete 3 simple TODOs in `src/main.rs`:

1. **TODO 1**: Push first element (10) - watch capacity jump to 4!
2. **TODO 2**: Push more elements (20, 30, 40, 50) - see capacity double to 8!
3. **TODO 3**: Use `Vec::with_capacity(10)` to reserve space upfront

## Run & Test

### Run the Program

```bash
cargo run
```

The program shows you **exactly** what happens to length and capacity as you add elements.

### Test Your Solution

```bash
cargo test
```

## Key Concepts

**Length vs Capacity (Simple!)**

- **Length** = How many items are in the vector right now
- **Capacity** = How much space is allocated (room for growth)

**What You'll See:**

```
Empty vector:        Length: 0  Capacity: 0  (nothing yet)
After 1 element:     Length: 1  Capacity: 4  (Rust allocated space for 4!)
After 5 elements:    Length: 5  Capacity: 8  (grew from 4 to 8!)
```

**Why?** Rust allocates extra space so it doesn't have to reallocate memory every time you add an item.

**Pro tip:** If you know you'll need space for 100 items, use `Vec::with_capacity(100)` to allocate it all at once!