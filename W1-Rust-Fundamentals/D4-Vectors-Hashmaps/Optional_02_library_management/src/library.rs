use crate::book::Book;
use std::collections::{HashMap, HashSet};

// TODO: Add two more fields: a HashMap<String, Vec<String>> to track borrowers, and a HashSet<String> of available ISBNs
pub struct Library {
    books: Vec<Book>,
    // TODO: Add two more fields here (HashMap and HashSet)
}

impl Library {
    // TODO: Initialize all three collections as empty
    pub fn new() -> Self {
        Self {
            books: Vec::new(),
            // TODO: Initialize borrowers and available_isbns here
        }
    }

    // TODO: Push the book into books and insert its ISBN into available_isbns
    pub fn add_book(&mut self, _book: Book) {
        // Implementation needed
    }

    // TODO: Search books by ISBN and return an immutable reference, or None
    pub fn find_book_by_isbn(&self, _isbn: &str) -> Option<&Book> {
        None
    }

    // TODO: Same as above but return a mutable reference
    pub fn find_book_by_isbn_mut(&mut self, _isbn: &str) -> Option<&mut Book> {
        None
    }

    // TODO: Return true if the ISBN is in available_isbns
    pub fn is_book_available(&self, _isbn: &str) -> bool {
        false
    }

    // TODO: Mark book as borrowed, remove from available_isbns, add to borrower's list; return success
    pub fn borrow_book(&mut self, _borrower_name: &str, _isbn: &str) -> bool {
        false
    }

    // TODO: Mark book as returned, add back to available_isbns, remove from borrower's list; return success
    pub fn return_book(&mut self, _borrower_name: &str, _isbn: &str) -> bool {
        false
    }

    // TODO: Return references to all books whose author matches _author
    pub fn get_books_by_author(&self, _author: &str) -> Vec<&Book> {
        vec![]
    }

    // TODO: Return references to all books where is_available is false
    pub fn get_borrowed_books(&self) -> Vec<&Book> {
        vec![]
    }

    // TODO: Return the ISBNs borrowed by _borrower_name, or empty Vec if not found
    pub fn get_borrower_books(&self, _borrower_name: &str) -> Vec<String> {
        vec![]
    }

    pub fn get_all_books(&self) -> &Vec<Book> {
        &self.books
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// struct fields:
//   - Look up: HashMap, HashSet, struct field declarations
//
// add_book:
//   - Look up: Vec::push, HashSet::insert, Book::get_isbn
//
// find_book_by_isbn / find_book_by_isbn_mut:
//   - Look up: Iterator::find, iter vs iter_mut, Option
//
// borrow_book / return_book:
//   - The entry API handles inserting a default Vec before pushing
//   - Look up: HashMap::entry, Entry::or_insert_with, Vec::retain
//
// get_books_by_author / get_borrowed_books:
//   - Look up: Iterator::filter, Iterator::collect
