+++
title = "Day 9 - Closures"
description = "Master anonymous functions and closures to write concise, functional-style Rust code."
+++

# Day 9 - Closures

Learn to use closures for functional programming patterns and efficient callback mechanisms in Rust.

## Learning Objectives

- Understand closure syntax and semantics
- Learn the three closure traits: Fn, FnMut, FnOnce
- Capture environment variables in closures
- Use closures with iterators and combinators
- Understand move semantics with closures
- Master when to use each closure type

## Exercises

### Core Exercises
- **01_closure_basics** - Basic closure syntax and usage
- **02_closure_fn** - Closures that borrow immutably (Fn)
- **03_closure_fn_mut** - Closures that borrow mutably (FnMut)
- **04_closure_fn_once** - Closures that take ownership (FnOnce)

## Key Concepts

- **Closures**: Anonymous functions that can capture their environment
- **Fn Trait**: Immutable borrow of captured variables
- **FnMut Trait**: Mutable borrow of captured variables
- **FnOnce Trait**: Takes ownership of captured variables
- **Move Keyword**: Force closure to take ownership
- **Type Inference**: Compiler infers closure types
- **Capture Modes**: By reference, by mutable reference, by value
