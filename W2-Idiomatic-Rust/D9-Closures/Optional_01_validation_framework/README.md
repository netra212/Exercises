+++
title = "Optional 01 Closure Calculator"
description = "Learn closure basics through simple calculator operations"
+++

## Background & Objectives

Learn how closures work in Rust by building simple calculator functions. This exercise focuses on the fundamentals of closures without complex abstractions.

This exercise teaches you:
- Closure syntax (`|parameters| expression`)
- Passing closures as function parameters
- Using closures with iterators (map, filter)
- The `impl Fn` trait syntax
- Calling closures

## Specs

### Project Structure

The project has two main files:
- `src/main.rs` - Main program with interactive calculator demos
- `src/calculator.rs` - Calculator functions using closures (3 TODOs)

### Your Tasks

You need to complete **3 TODOs** in `src/calculator.rs`:

1. **TODO 1**: Implement `apply_operation(a, b, operation)`
   - Takes two numbers and an operation closure
   - Returns the result of calling the closure with both numbers

2. **TODO 2**: Implement `apply_to_each(numbers, transform)`
   - Takes a vector and a transform closure
   - Applies the transform to each number using `.iter().map()`
   - Returns a new Vec with transformed values

3. **TODO 3**: Implement `filter_numbers(numbers, predicate)`
   - Takes a vector and a predicate closure
   - Filters numbers using `.into_iter().filter()`
   - Returns only numbers where predicate returns true

### How It Should Work

The interactive menu allows you to:
1. **Basic operations** - Add, subtract, multiply, divide using closures
2. **Transform numbers** - Double, square, negate numbers
3. **Filter numbers** - Get even, odd, positive numbers
4. **Exit** - Quit the program

## Run & Test

### Run the Program

```bash
cargo run
```

Try the different calculator options to see closures in action!

### Test Your Solution

```bash
cargo test
```

Only 6 tests - super simple!

## Key Concepts

- **Closure syntax**: `|x, y| x + y`
- **Passing closures**: `impl Fn(i32, i32) -> i32`
- **Calling closures**: `operation(a, b)`
- **Iterator + closures**: `.map(|n| n * 2)`
- **Filter with closures**: `.filter(|n| n % 2 == 0)`

## Learning Goals

This exercise teaches you to:
1. Write closure syntax correctly
2. Pass closures as function parameters
3. Call closures within functions
4. Use closures with iterator methods
5. Understand when closures are useful

No generics, no Box, no PhantomData - just pure closure basics! 🚀
