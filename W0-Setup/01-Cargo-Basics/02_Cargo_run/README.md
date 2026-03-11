+++
title = "02 Cargo Run"
description = "Learn how to build and run Rust programs in one command."
+++

## Background & Objectives

Use `cargo run` to compile and execute your Rust programs in a single command.

## Specs

### Run Your Program

Learn about:
- `cargo run` - builds and runs the program
- `cargo run --release` - builds with optimizations and runs
- Passing arguments to your program

## Run

```bash
cargo run
cargo run --release
cargo run -- arg1 arg2  # Pass arguments after --
```

## Key Concepts

- **cargo run = cargo build + execute** (convenience command)
- Arguments after `--` are passed to your program, not cargo
- Automatically rebuilds if source code changed
- Uses debug build by default (add `--release` for optimized build)
