+++
title = "Axum SQLX Books with PostgreSQL"
description = "Book management application with database integration"
+++


## Background & Objectives

Build a production-ready book management application using Axum, SQLX, and PostgreSQL. This exercise teaches database integration, migrations, and async database operations.

## Specs

Complete the TODOs in `src/domain/book/book.rs` to implement:
- **`get_all`** - Fetch all books ordered by ID descending
- **`get_by_id`** - Fetch a specific book by ID (handle RowNotFound error)
- **`create`** - Insert a new book and return it with CREATED status
- **`update`** - Update a book using COALESCE for partial updates (handle RowNotFound error)
- **`delete`** - Delete a book and return its ID (handle RowNotFound error)

Use `sqlx::query_as!` for type-safe queries.

### Run the Program

```bash
cargo run
```

### Test the Program

```bash
cargo test
```

## Key Concepts

- Database migrations with SQLX
- Async database operations and connection pooling