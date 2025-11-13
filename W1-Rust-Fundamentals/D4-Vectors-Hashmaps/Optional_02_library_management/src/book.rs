// TODO: Define Book struct with the following fields:
// - title: String
// - author: String
// - isbn: String
// - is_available: bool
// Look up struct definition in Rust documentation
pub struct Book {
    pub title: String,
    // Add more fields here
}

impl Book {
    // TODO: Implement new() function to create a new Book
    // All books start as available (is_available = true)
    // Look up struct initialization and to_string() in Rust documentation
    pub fn new(_title: &str, _author: &str, _isbn: &str) -> Self {
        Self {
            title: String::new(),
            // Initialize other fields here
        }
    }

    pub fn get_title(&self) -> &str {
        &self.title
    }

    pub fn get_author(&self) -> &str {
        // TODO: Return reference to author
        ""
    }

    pub fn get_isbn(&self) -> &str {
        // TODO: Return reference to isbn
        ""
    }

    pub fn is_available(&self) -> bool {
        // TODO: Return is_available value
        false
    }

    // TODO: Implement borrow_book() method
    // This should set is_available to false
    // Look up mutable struct methods in Rust documentation
    pub fn borrow_book(&mut self) {
        // Implementation needed
    }

    // TODO: Implement return_book() method
    // This should set is_available to true
    pub fn return_book(&mut self) {
        // Implementation needed
    }

    // TODO: Implement to_string() method
    // Format: "Title by Author (ISBN: isbn) - Available/Borrowed"
    // Use an if statement to determine status based on is_available
    // Look up string formatting in Rust documentation
    pub fn to_string(&self) -> String {
        String::new()
    }
}
