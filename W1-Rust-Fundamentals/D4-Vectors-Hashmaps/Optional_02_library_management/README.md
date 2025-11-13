+++
title = "Optional 02 Library Management"
description = "Build a library management system using Vectors, HashMaps, and HashSets"
+++

## Background & Objectives

Build a complete library management system that tracks books, borrowers, and availability. This exercise combines multiple data structures to create a real-world application.

This exercise integrates concepts you've learned:
- Structs with multiple fields
- Vectors for storing collections of Books
- HashMaps for tracking borrower-to-books relationships
- HashSets for fast lookup of available books
- Mutable references and borrowing rules
- String manipulation and formatting

## Specs

### Project Structure

The project has three main files:
- `src/main.rs` - Main program with interactive menu system
- `src/book.rs` - Book struct representing a library book
- `src/library.rs` - Library struct managing all books and borrowers

### Your Tasks

#### In `src/book.rs`:
1. **TODO 1**: Define Book struct with fields: title, author, isbn, is_available
2. **TODO 2**: Implement `new()` constructor
3. **TODO 3**: Implement getter methods: `get_author()`, `get_isbn()`, `is_available()`
4. **TODO 4**: Implement `borrow_book()` to mark book as borrowed
5. **TODO 5**: Implement `return_book()` to mark book as available
6. **TODO 6**: Implement `to_string()` for displaying book info

#### In `src/library.rs`:
1. **TODO 1**: Define Library struct with:
   - `books: Vec<Book>` - all books in the library
   - `borrowers: HashMap<String, Vec<String>>` - borrower name to borrowed ISBNs
   - `available_isbns: HashSet<String>` - fast lookup for available books

2. **TODO 2**: Implement `new()` to create empty library
3. **TODO 3**: Implement `add_book()` to add book to collection
4. **TODO 4**: Implement `find_book_by_isbn()` and `find_book_by_isbn_mut()`
5. **TODO 5**: Implement `is_book_available()` using HashSet
6. **TODO 6**: Implement `borrow_book()` to:
   - Mark book as borrowed
   - Remove from available_isbns
   - Add to borrower's list in HashMap
7. **TODO 7**: Implement `return_book()` to reverse the borrowing process
8. **TODO 8**: Implement `get_books_by_author()` to filter by author
9. **TODO 9**: Implement `get_borrowed_books()` to list all borrowed books
10. **TODO 10**: Implement `get_borrower_books()` to see what someone borrowed

### Initial Library Books

The library starts with 4 Rust books:
- "The Rust Programming Language" by Steve Klabnik (ISBN: 978-1593278281)
- "Programming Rust" by Jim Blandy (ISBN: 978-1492052593)
- "Rust in Action" by Tim McNamara (ISBN: 978-1617294556)
- "Zero To Production In Rust" by Luca Palmieri (ISBN: 978-B0BHLDMFDQ)

### How It Should Work

The interactive menu allows you to:
1. **List all books** - See all books with their status (Available/Borrowed)
2. **Search by author** - Find all books by a specific author
3. **Borrow a book** - Enter your name and ISBN to borrow
4. **Return a book** - Enter your name and ISBN to return
5. **View borrowed books** - See all currently borrowed books
6. **Exit** - Quit the program

## Run & Test

### Run the Program

```bash
cargo run
```

Try borrowing and returning books to test your implementation!

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- **Structs**: Creating custom data types (Book, Library)
- **Vec<T>**: Dynamic arrays for storing collections
- **HashMap<K, V>**: Key-value pairs for borrower tracking
- **HashSet<T>**: Unique values for fast availability lookup
- **Ownership**: Managing mutable and immutable references
- **Iterator methods**: filter, find, collect for searching
- **Option<T>**: Handling cases where items might not exist
- **Mutable methods**: Methods that modify struct state (&mut self)

## Learning Goals

This exercise teaches you to:
1. Combine multiple data structures to solve a real problem
2. Understand when to use Vec vs HashMap vs HashSet
3. Work with nested collections (Vec inside HashMap)
4. Manage mutable state across multiple data structures
5. Use Rust's type system to prevent bugs (Option for missing items)
