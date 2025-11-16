+++
title = "validator crate"
description = "Optional exercise demonstrating the validator crate for struct validation"
+++

## Background & Objectives

Learn how to use the `validator` crate to perform declarative validation on Rust structs. This crate provides derive macros and built-in validators that make it easy to validate complex data structures with detailed error messages per field.

## Specs

The code in `src/main.rs` demonstrates a complete implementation using the `validator` crate. Study the `User` struct and `create_user()` function to understand:

1. **Derive macro**: Using `#[derive(Validate)]` to enable validation
2. **Field validators**: Built-in validators like `#[validate(length(...))]`, `#[validate(email)]`, `#[validate(range(...))]`
3. **Validation errors**: The `ValidationErrors` type provides detailed error information per field
4. **Validation method**: Calling `.validate()` to check all constraints

### Run the Program

```bash
cargo run
```

### Expected Output

The program demonstrates four scenarios:
1. Valid user (username, email, and age all valid)
2. Invalid username (too short - less than 3 characters)
3. Invalid email (not a valid email format)
4. Invalid age (under 18)

## Key Concepts

### Declarative Validation

```rust
#[derive(Debug, Validate)]
struct User {
    #[validate(length(min = 3))]
    username: String,

    #[validate(email)]
    email: String,

    #[validate(range(min = 18))]
    age: u8,
}
```

### Built-in Validators

The `validator` crate provides many built-in validators:
- `length(min = ?, max = ?)` - String length validation
- `email` - Email format validation
- `range(min = ?, max = ?)` - Numeric range validation
- `url` - URL format validation
- `regex` - Custom regex pattern matching
- `must_match` - Field comparison
- And many more...

### Using Validation

```rust
fn create_user(username: &str, email: &str, age: u8) -> Result<User, ValidationErrors> {
    let user = User {
        username: username.to_string(),
        email: email.to_string(),
        age,
    };

    user.validate()?;  // Returns detailed errors if validation fails
    Ok(user)
}
```

### Benefits

- **Declarative**: Validation rules defined directly on struct fields
- **Comprehensive**: Built-in validators for common patterns
- **Detailed errors**: Per-field error messages with context
- **Type-safe**: Compile-time checking of validation attributes
- **Maintainable**: All validation logic in one place

### Comparison: validator vs Manual Validation

**With validator:**
```rust
#[derive(Validate)]
struct User {
    #[validate(email)]
    email: String,
}

user.validate()?;
```

**Without validator (manual):**
```rust
struct User {
    email: String,
}

if !user.email.contains('@') || !user.email.contains('.') {
    return Err("Invalid email format".to_string());
}
// ... more complex email validation logic
```

## Resources

- [validator crate documentation](https://docs.rs/validator/)
- [Available validators](https://github.com/Keats/validator#usage)
