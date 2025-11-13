use crate::book::Book;
use std::collections::{HashMap, HashSet};

// TODO: Define Library struct with the following fields:
// - A vector to store all Book instances
// - A map to track which borrower has which books (borrower name -> ISBNs)
// - A set to quickly check which book ISBNs are available
// Look up Vec, HashMap, and HashSet in Rust documentation
pub struct Library {
    books: Vec<Book>,
    // TODO: Add two more fields here (HashMap and HashSet)
}

impl Library {
    // TODO: Implement new() function to create an empty library
    // Initialize all collections as empty
    // Look up Vec::new(), HashMap::new(), HashSet::new() in Rust documentation
    pub fn new() -> Self {
        Self {
            books: Vec::new(),
            // TODO: Initialize borrowers and available_isbns here
        }
    }

    // TODO: Implement add_book() method
    // Add a book to the books vector
    // Add its ISBN to available_isbns HashSet
    // Look up Vec push and HashSet insert methods in Rust documentation
    pub fn add_book(&mut self, _book: Book) {
        // Implementation needed
    }

    // TODO: Implement find_book_by_isbn() method
    // Search through the books vector and return an Option<&Book>
    // Return None if not found
    // Look up iterator methods and Option in Rust documentation
    pub fn find_book_by_isbn(&self, _isbn: &str) -> Option<&Book> {
        None
    }

    // TODO: Implement find_book_by_isbn_mut() method (mutable version)
    // Same as above but returns Option<&mut Book> for modifications
    // Look up mutable references and iter_mut in Rust documentation
    pub fn find_book_by_isbn_mut(&mut self, _isbn: &str) -> Option<&mut Book> {
        None
    }

    // TODO: Implement is_book_available() method
    // Check if ISBN exists in available_isbns HashSet
    // Look up HashSet contains method in Rust documentation
    pub fn is_book_available(&self, _isbn: &str) -> bool {
        false
    }

    // TODO: Implement borrow_book() method
    // Parameters: borrower_name: &str, isbn: &str
    // Steps:
    // 1. Check if book is available using available_isbns
    // 2. Find the book and call its borrow_book() method
    // 3. Remove ISBN from available_isbns
    // 4. Add ISBN to the borrower's list in borrowers HashMap
    // Return true if successful, false if book not available
    // Look up HashMap entry API in Rust documentation
    pub fn borrow_book(&mut self, _borrower_name: &str, _isbn: &str) -> bool {
        false
    }

    // TODO: Implement return_book() method
    // Parameters: borrower_name: &str, isbn: &str
    // Steps:
    // 1. Find the book and call its return_book() method
    // 2. Add ISBN back to available_isbns
    // 3. Remove ISBN from the borrower's list in borrowers HashMap
    // Return true if successful
    // Look up HashMap get_mut and Vec retain methods in Rust documentation
    pub fn return_book(&mut self, _borrower_name: &str, _isbn: &str) -> bool {
        false
    }

    // TODO: Implement get_books_by_author() method
    // Return a Vec of references to books by the given author
    // Look up iterator filter and collect methods in Rust documentation
    pub fn get_books_by_author(&self, _author: &str) -> Vec<&Book> {
        vec![]
    }

    // TODO: Implement get_borrowed_books() method
    // Return a Vec of all currently borrowed books (is_available = false)
    // Look up iterator filter in Rust documentation
    pub fn get_borrowed_books(&self) -> Vec<&Book> {
        vec![]
    }

    // TODO: Implement get_borrower_books() method
    // Return the list of ISBNs borrowed by a specific person
    // Return empty Vec if borrower not found
    // Look up HashMap get method in Rust documentation
    pub fn get_borrower_books(&self, _borrower_name: &str) -> Vec<String> {
        vec![]
    }

    pub fn get_all_books(&self) -> &Vec<Book> {
        &self.books
    }
}
