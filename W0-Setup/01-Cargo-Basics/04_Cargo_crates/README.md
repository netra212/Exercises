+++
title = "04 Cargo Crates"
description = "Learn about crates - Rust's package system and crates.io."
+++

## Background & Objectives

Discover how to find, add, and use external crates (libraries) from crates.io in your Rust projects.

## Specs

### Working with Crates

Learn about:
- **crates.io** - the official Rust package registry
- **Adding dependencies** with `cargo add`
- **Documentation** at docs.rs
- **Semantic versioning** for dependencies

## Run

```bash
# Search for crates
cargo search serde

# Add a crate
cargo add serde

# View documentation
cargo doc --open
```

## Key Concepts

- **Crate** = Rust package/library
- **crates.io** hosts over 100,000 crates
- **docs.rs** provides documentation for all published crates
- **Cargo.lock** ensures reproducible builds by pinning exact versions
- Dependencies are downloaded to `~/.cargo/registry`
