+++
title = "01 Print Variables"
description = "Learn how to declare and print variables in Rust."
+++


## Background & Objectives

Let's start with the fundamentals of Rust programming! In this first exercise, you'll create a simple greeting message and learn about variables, string literals, and the `to_string()` method.

## Specs

### Complete the Greeting Function

Open `src/main.rs` and look at the `get_greeting()` function. You'll see:

```rust
fn get_greeting() -> String {
    // TODO: Create a greeting message that says "Hello, Rust!"
    let message = "Hello, World!";
    message.to_string()
}
```

**Your task:**
- Modify the message variable to greet Rust instead of World

This simple change will teach you about:
- Declaring variables with `let`
- String literals (text in double quotes)
- Converting string literals to owned Strings with `.to_string()`

## Run & Test

### Run the Program

```bash
cargo run
```

You should see your greeting message printed to the console.

### Test Your Solution

```bash
cargo test
```

The test verifies that your code contains "Rust" and doesn't contain "World".

## Key Concepts

- **Variables** are declared with the `let` keyword
- **String literals** (`&str`) are text in double quotes like `"Hello, Rust!"`
- **The `.to_string()` method** converts a string literal to an owned `String`
- **Variables in Rust are immutable by default** - the value can't be changed after assignment
- **Functions** use `-> Type` to specify their return type
