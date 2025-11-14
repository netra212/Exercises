+++
title = "Shopping Cart with Lifetimes"
description = "Build a shopping cart that holds references to products in a catalog"
+++

## Background & Objectives

This exercise teaches you how to use lifetime annotations with structs that hold references. You'll build a shopping cart system where the cart holds references to products in a catalog, demonstrating a key lifetime concept: **references cannot outlive the data they point to**.

This builds on the library management system you created in Week 1, Day 4!

## Specs

The structs are already defined. Your task is to implement the methods:
- `src/product.rs` - Implement Product::new() (1 TODO)
- `src/catalog.rs` - Implement Catalog methods (3 TODOs)
- `src/cart.rs` - Implement Cart methods with lifetime parameter (3 TODOs)

### The Challenge

The cart will store **references** to products rather than owning them. This means:
- Products live in the catalog
- Cart just borrows references to those products
- Cart cannot outlive the catalog (Rust enforces this!)

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

### Verify the Solution

```bash
RUSTFLAGS="--cfg solution_exists" cargo test --features solution
```

## Key Concepts

- **Lifetime Parameters in Structs**: `struct Cart<'a>` means the cart has a lifetime parameter
- **References Must Not Outlive Data**: Cart cannot live longer than the catalog it references
- **Lifetime Annotations**: `&'a Product` ties the reference lifetime to the struct's lifetime
- **The "Aha Moment"**: Try to return a cart from a function where the catalog is local - the compiler will stop you!

## Why This Matters

In real applications:
- Database query results often return references to connection pools
- Web frameworks pass references to request data
- Parsers return slices/references to the original input

Understanding lifetimes helps you design APIs that are both efficient and safe.

## Tips

- Start with `Product::new()` - straightforward constructor (1 TODO)
- Then `Catalog` methods - owns the products, no lifetime needed (3 TODOs)
- Finally `Cart` methods - holds references, lifetime already defined (3 TODOs)
- Notice the struct definitions:
  - `Product` and `Catalog` have no lifetime parameters (they own their data)
  - `Cart<'a>` has lifetime parameter (it borrows data)
- The `impl<'a> Cart<'a>` is already done - focus on the method implementations
- Focus on understanding WHY Cart needs `<'a>` but Catalog doesn't
