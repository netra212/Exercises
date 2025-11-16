+++
title = "thiserror crate"
description = "Exercise for using the thiserror crate for declarative error types"
+++

## Background & Objectives

Learn how to use the `thiserror` crate to create clean, declarative custom error types in Rust. Understand how `thiserror` automatically implements the `Display` and `Error` traits, and supports error variants with associated data.

## Specs

The code in `src/main.rs` demonstrates a complete implementation of `thiserror`. Study the example to understand:

1. **Declarative error definitions**: Using `#[derive(Error, Debug)]` to automatically implement error traits
2. **Error messages with `#[error(...)]`**: Inline error messages that support formatting and interpolation
3. **Error variants with data**: How to include contextual information (like product name and price) in error variants
4. **Automatic Display implementation**: The `#[error(...)]` attribute automatically implements the Display trait

### Run the Program

```bash
cargo run
```

### Expected Output

The program demonstrates three validation scenarios:
- Empty product name (out of stock error)
- Product price too high (too expensive error)
- Valid product (success)

## Key Concepts

- Using `thiserror` to reduce boilerplate code
- Declarative error messages with `#[error("...")]` attribute
- Error variants that carry data: `OutOfStock(String)`, `TooExpensive(String, f64)`
- Automatic implementation of `Display` and `Error` traits
- String interpolation in error messages using `{0}`, `{1}`, etc.

## Comparison: thiserror vs Manual Implementation

**With thiserror:**
```rust
#[derive(Error, Debug)]
enum ProductError {
    #[error("Product '{0}' is out of stock")]
    OutOfStock(String),
}
```

**Without thiserror (manual):**
```rust
#[derive(Debug)]
enum ProductError {
    OutOfStock(String),
}

impl fmt::Display for ProductError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ProductError::OutOfStock(name) => write!(f, "Product '{}' is out of stock", name),
        }
    }
}

impl std::error::Error for ProductError {}
```

The `thiserror` crate eliminates the need to manually implement `Display` and `Error` traits!
