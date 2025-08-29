+++
title = "Late Excuse Traits Comparison with Std"
description = "Comparing custom traits with standard library traits"
+++


## Background & Objectives

This exercise demonstrates how to implement custom comparison traits and relates them to standard library traits like PartialEq and Ord.

## Specs

Complete the TODOs in `src/late_excuse.rs` to implement comparison traits:

1. Derive Debug and Eq for LateExcuse struct
2. Initialize all fields from parameters in new()
3. Calculate effectiveness using the formula: (creativity * 5) + (believability * 10) - (reuse_count / 20)
4. Return a reference to the text field
5. Implement Ord trait to make LateExcuse fully orderable based on effectiveness
6. Implement PartialOrd trait for partial ordering
7. Implement PartialEq trait for equality comparison based on effectiveness
8. Implement Eq trait as a marker trait

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Implementing custom comparison traits
- Understanding standard library trait patterns
- Ord, PartialOrd, PartialEq, and Eq traits
- Deriving vs implementing traits manually