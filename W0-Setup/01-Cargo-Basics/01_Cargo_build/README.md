+++
title = "01 Cargo Build"
description = "Learn how to build Rust projects using cargo build command."
+++

## Background & Objectives

Master the `cargo build` command - the foundation of compiling Rust projects.

## Specs

### Build Your First Project

Learn about:
- `cargo build` - compiles in debug mode (fast compilation, slower runtime)
- `cargo build --release` - compiles with optimizations (slower compilation, faster runtime)
- Build artifacts location (`target/debug/` or `target/release/`)

## Run

```bash
cargo build
cargo build --release
```

## Key Concepts

- **Debug builds** are unoptimized but compile quickly (good for development)
- **Release builds** are optimized for performance (use for production)
- **target/ directory** contains all build artifacts
- **Incremental compilation** makes subsequent builds faster
