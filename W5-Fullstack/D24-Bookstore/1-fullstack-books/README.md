+++
title = "Fullstack Bookstore"
description = "Build a production-ready bookstore application with validation, CRUD operations, and beautiful UI"
+++

# Fullstack Bookstore

Build a complete bookstore application with input validation, image handling, and advanced server functions.

## Objectives

Implement the server functions and complete the bookstore application:

### Server Functions (`app/src/domain/books/books_services.rs`)
Complete the TODOs in these server functions:
- **`get_books`** - Fetch all books from database
- **`add_book`** - Create a new book with validation (title, author, year, optional img_url)
- **`delete_book`** - Delete book by unid

### Validation
The `BookForm` uses the `validator` crate with rules:
- Title: minimum 3 characters
- Author: minimum 3 characters
- Year: between 1000 and 2100
- Image URL: optional field

### Database Layer (`app/src/domain/books/books_db.rs`)
Implement database operations with SQLx `query_as!` macro, handling optional `img_url` field

### UI Components
Complete TODOs in:
- `books_list.rs` - Display books in grid layout with images and delete buttons

## Quick Start

```bash
# Install dependencies
pnpm i

# Run the app
cargo leptos watch
```

## Key Concepts

- Server functions with input validation
- Custom validation rules with error messages
- Optional database fields (img_url)
- Resource pattern for reactive book list
- ServerMultiAction for CRUD operations
- Toast notifications for user feedback