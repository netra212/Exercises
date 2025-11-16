+++
title = "return early"
description = "Exercise demonstrating the early return pattern for error handling"
+++

## Background & Objectives

Learn the "early return" pattern for error handling in Rust. This pattern validates inputs one at a time and returns immediately upon encountering the first error, avoiding deeply nested if-else structures and improving code readability.

## Specs

The code in `src/main.rs` demonstrates a complete implementation of the early return pattern. Study the `validate_shipping()` function to understand:

1. **Sequential validation**: Each check is performed one at a time
2. **Immediate error return**: As soon as a validation fails, the function returns with an error
3. **Fail-fast behavior**: Only the first error is reported, not all errors
4. **Guard clauses**: Using early returns as guard clauses to validate preconditions

### Run the Program

```bash
cargo run
```

### Expected Output

The program demonstrates four validation scenarios:
- Multiple invalid fields (returns first error only - address too short)
- Invalid zip code (fails at zip validation)
- Invalid weight (fails at weight validation)
- Valid shipping data (all checks pass)

## Key Concepts

### Early Return Pattern

```rust
fn validate_shipping(address: &str, zip: &str, weight: f64) -> Result<String, String> {
    // Check 1 - return immediately if invalid
    if address.len() < 5 {
        return Err("Address too short".to_string());
    }

    // Check 2 - return immediately if invalid
    if zip.len() != 5 || !zip.chars().all(|c| c.is_ascii_digit()) {
        return Err("Zip code must be 5 digits".to_string());
    }

    // Check 3 - return immediately if invalid
    if weight <= 0.0 || weight > 50.0 {
        return Err("Weight must be between 0 and 50 kg".to_string());
    }

    // All checks passed
    Ok("Shipping is valid".to_string())
}
```

### Benefits

- **Readability**: Flat code structure without nested conditionals
- **Maintainability**: Easy to add or remove validation checks
- **Performance**: Stops at the first error (fail-fast)
- **Clarity**: Each validation is independent and clear

### Comparison: Early Return vs Nested If-Else

**With early return:**
```rust
if !valid1 { return Err(...); }
if !valid2 { return Err(...); }
if !valid3 { return Err(...); }
Ok(...)
```

**Without early return (nested):**
```rust
if valid1 {
    if valid2 {
        if valid3 {
            Ok(...)
        } else { Err(...) }
    } else { Err(...) }
} else { Err(...) }
```
