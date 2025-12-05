+++
title = "Simple Counter RwSignal"
description = "Exercise for RwSignal in Leptos"
+++

## Background & Objectives

Learn to use `RwSignal` for combined read/write access. This exercise shows the difference between separate read/write signals and unified RwSignal.

## Specs

Complete the TODOs in `tests/rw_signal_tests.rs`:
- Implement `create_test_counter()` helper function using RwSignal

Study `src/rw_signal_counter.rs` to see how RwSignal works.

### Run the Program

```bash
trunk serve --open
```

### Test the Program

```bash
wasm-pack test --node
```
