+++
title = "chaining"
description = "Exercise demonstrating Result combinators for chaining operations"
+++

## Background & Objectives

Learn how to chain operations on `Result` types using combinators like `and_then()`, `map()`, and `or_else()`. These methods allow you to compose multiple operations that can fail without using explicit `match` statements or the `?` operator, creating clean and expressive error handling pipelines.

## Specs

The code in `src/main.rs` demonstrates a complete implementation of Result chaining. Study the coupon validation pipeline to understand:

1. **`and_then()`**: Chain operations that return `Result`, stopping at the first error
2. **`map()`**: Transform the success value without changing the error type
3. **`or_else()`**: Provide fallback behavior when an error occurs
4. **Method chaining**: Combine multiple operations in a functional pipeline

### Run the Program

```bash
cargo run
```

### Expected Output

The program demonstrates four scenarios:
1. Valid coupon "SAVE20" - full chain executes successfully
2. Invalid coupon "INVALID" - chain stops at validation error
3. Invalid coupon with fallback - uses `or_else()` to apply 0% discount instead of failing
4. Empty coupon code - fails at parsing stage

## Key Concepts

### Result Combinators

**`and_then()`** - Chain operations that return Result:
```rust
parse_code("save20")                    // Result<String, String>
    .and_then(validate_code)             // If Ok, validate; if Err, skip
    .map(|discount| apply_discount(...)) // If Ok, apply; if Err, skip
```

**`map()`** - Transform the Ok value:
```rust
Result<f64, String>
    .map(|discount| apply_discount(discount, price))  // f64 -> f64
// Returns: Result<f64, String>
```

**`or_else()`** - Provide fallback on error:
```rust
validate_code(code)
    .or_else(|_| Ok::<f64, String>(0.0))  // Use 0% discount if invalid
```

### The Pipeline

```rust
let result = parse_code("save20")           // Step 1: Parse and uppercase
    .and_then(validate_code)                 // Step 2: Validate against known codes
    .map(|discount| apply_discount(...));    // Step 3: Apply discount to price
```

This chain:
- Parses the coupon code (converts to uppercase)
- If parsing succeeds, validates the code
- If validation succeeds, applies the discount
- If any step fails, the error propagates and remaining steps are skipped

### Benefits

- **Declarative**: Read like a pipeline of transformations
- **Composable**: Easy to add or remove steps
- **Type-safe**: Compiler ensures correct types at each step
- **No explicit error handling**: Errors propagate automatically
- **Functional style**: Avoids nested match statements

### Comparison: Chaining vs Match

**With chaining:**
```rust
parse_code(input)
    .and_then(validate_code)
    .map(|d| apply_discount(d, price))
```

**Without chaining (nested match):**
```rust
match parse_code(input) {
    Ok(code) => match validate_code(code) {
        Ok(discount) => Ok(apply_discount(discount, price)),
        Err(e) => Err(e),
    },
    Err(e) => Err(e),
}
```
