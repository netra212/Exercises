+++
title = "03 Cargo.toml"
description = "Understand Cargo.toml - the manifest file for Rust projects."
+++

## Background & Objectives

Learn about Cargo.toml - the configuration file that defines your project's metadata and dependencies.

## Specs

### Understand Cargo.toml Structure

Key sections:
- `[package]` - project name, version, edition
- `[dependencies]` - external crates your project needs
- `[dev-dependencies]` - dependencies only for tests
- `[features]` - optional functionality

## Run

```bash
# View your Cargo.toml
cat Cargo.toml

# Add a dependency
cargo add serde
```

## Key Concepts

- **Cargo.toml** is written in TOML format (Tom's Obvious Minimal Language)
- **Edition** determines which Rust language features are available
- **Semantic versioning** (e.g., "1.0.0") for dependency versions
- **cargo add** command adds dependencies automatically
