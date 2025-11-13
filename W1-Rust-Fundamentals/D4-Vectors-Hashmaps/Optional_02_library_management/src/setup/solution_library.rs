// * 🧪 RUSTFLAGS="--cfg solution_exists" cargo test --features solution

use super::solution_book::Book;
use std::collections::{HashMap, HashSet};

// TODO: Define Library struct with the following fields:
// - books: Vec<Book>
// - borrowers: HashMap<String, Vec<String>> (borrower name -> list of borrowed ISBNs)
// - available_isbns: HashSet<String> (for fast lookup of available books)
// Look up struct definition and collections in Rust documentation
pub struct Library {
    books: Vec<Book>,
    borrowers: HashMap<String, Vec<String>>,
    available_isbns: HashSet<String>,
}

impl Library {
    // TODO: Implement new() function to create an empty library
    // Initialize all collections as empty
    // Look up Vec::new(), HashMap::new(), HashSet::new() in Rust documentation
    pub fn new() -> Self {
        Self {
            books: Vec::new(),
            borrowers: HashMap::new(),
            available_isbns: HashSet::new(),
        }
    }

    // TODO: Implement add_book() method
    // Add a book to the books vector
    // Add its ISBN to available_isbns HashSet
    // Look up Vec push and HashSet insert methods in Rust documentation
    pub fn add_book(&mut self, book: Book) {
        self.available_isbns.insert(book.get_isbn().to_string());
        self.books.push(book);
    }

    // TODO: Implement find_book_by_isbn() method
    // Search through the books vector and return an Option<&Book>
    // Return None if not found
    // Look up iterator methods and Option in Rust documentation
    pub fn find_book_by_isbn(&self, isbn: &str) -> Option<&Book> {
        self.books.iter().find(|book| book.get_isbn() == isbn)
    }

    // TODO: Implement find_book_by_isbn_mut() method (mutable version)
    // Same as above but returns Option<&mut Book> for modifications
    // Look up mutable references and iter_mut in Rust documentation
    pub fn find_book_by_isbn_mut(&mut self, isbn: &str) -> Option<&mut Book> {
        self.books.iter_mut().find(|book| book.get_isbn() == isbn)
    }

    // TODO: Implement is_book_available() method
    // Check if ISBN exists in available_isbns HashSet
    // Look up HashSet contains method in Rust documentation
    pub fn is_book_available(&self, isbn: &str) -> bool {
        self.available_isbns.contains(isbn)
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
    pub fn borrow_book(&mut self, borrower_name: &str, isbn: &str) -> bool {
        if !self.is_book_available(isbn) {
            return false;
        }

        if let Some(book) = self.find_book_by_isbn_mut(isbn) {
            book.borrow_book();
            self.available_isbns.remove(isbn);

            self.borrowers
                .entry(borrower_name.to_string())
                .or_insert_with(Vec::new)
                .push(isbn.to_string());

            true
        } else {
            false
        }
    }

    // TODO: Implement return_book() method
    // Parameters: borrower_name: &str, isbn: &str
    // Steps:
    // 1. Find the book and call its return_book() method
    // 2. Add ISBN back to available_isbns
    // 3. Remove ISBN from the borrower's list in borrowers HashMap
    // Return true if successful
    // Look up HashMap get_mut and Vec retain methods in Rust documentation
    pub fn return_book(&mut self, borrower_name: &str, isbn: &str) -> bool {
        if let Some(book) = self.find_book_by_isbn_mut(isbn) {
            book.return_book();
            self.available_isbns.insert(isbn.to_string());

            if let Some(borrowed_books) = self.borrowers.get_mut(borrower_name) {
                borrowed_books.retain(|book_isbn| book_isbn != isbn);
            }

            true
        } else {
            false
        }
    }

    // TODO: Implement get_books_by_author() method
    // Return a Vec of references to books by the given author
    // Look up iterator filter and collect methods in Rust documentation
    pub fn get_books_by_author(&self, author: &str) -> Vec<&Book> {
        self.books
            .iter()
            .filter(|book| book.get_author() == author)
            .collect()
    }

    // TODO: Implement get_borrowed_books() method
    // Return a Vec of all currently borrowed books (is_available = false)
    // Look up iterator filter in Rust documentation
    pub fn get_borrowed_books(&self) -> Vec<&Book> {
        self.books
            .iter()
            .filter(|book| !book.is_available())
            .collect()
    }

    // TODO: Implement get_borrower_books() method
    // Return the list of ISBNs borrowed by a specific person
    // Return empty Vec if borrower not found
    // Look up HashMap get method in Rust documentation
    pub fn get_borrower_books(&self, borrower_name: &str) -> Vec<String> {
        self.borrowers
            .get(borrower_name)
            .map(|books| books.clone())
            .unwrap_or_else(Vec::new)
    }

    pub fn get_all_books(&self) -> &Vec<Book> {
        &self.books
    }
}
