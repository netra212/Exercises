+++
title = "05 Rustfmt"
description = "Learn how to format Rust code automatically with rustfmt."
+++

## Background & Objectives

Master rustfmt - the official Rust code formatter that ensures consistent code style across your projects.

## Specs

### Format Your Code

Learn about:
- `cargo fmt` - formats all Rust files in the project
- `rustfmt.toml` - configure formatting rules
- Editor integration for automatic formatting

## Run

```bash
# Format all code
cargo fmt

# Check formatting without modifying files
cargo fmt -- --check
```

## Key Concepts

- **rustfmt** enforces consistent code style automatically
- **Configured via rustfmt.toml** for team preferences
- **IDE integration** formats code on save
- Part of **Rust's tooling philosophy**: automated, consistent, and opinionated
- Eliminates style debates - just run `cargo fmt`!
