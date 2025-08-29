+++
title = "Tweet Summarize"
description = "Creating a summarization trait for different content types"
+++


## Background & Objectives

This exercise demonstrates creating a practical trait for content summarization, showing how traits enable shared behavior across different data types.

## Specs

Complete the TODOs in `src/main.rs` to create a summarization trait:

1. Define a trait called Summary with a required method summarize_author and a default implementation for summarize
2. Implement Summary for NewsArticle with summarize_author returning the author's name
3. Implement Summary for Tweet with summarize_author returning "@{username}" and override summarize to return "📰 {username}: {content}"
4. Print "Breaking news! {summary}" using the Summary trait
5. Return a Tweet instance from a function using impl Trait syntax

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Designing practical traits for business logic
- Implementing traits for different content types
- Default trait implementations and overriding them
- Using impl Trait syntax in function parameters and return types