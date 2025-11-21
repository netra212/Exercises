+++
title = "axum backend books"
description = "Exercise for building a REST API with Axum"
+++

## Background & Objectives

Learn to build REST APIs with Axum. Complete the 6 TODOs in `src/domain/book/book.rs`.

## Specs

Implement these handlers:
- **`handle_book_not_found`** - Helper to return NOT_FOUND error
- **`get_all`** - Get all books with pagination
- **`get_by_id`** - Get a book by ID
- **`create`** - Create a new book
- **`update`** - Update a book by ID
- **`delete`** - Delete a book by ID

### Run the Program

```bash
cargo run
```

### Test the Program

```bash
cargo test
```
