// * 🧪 RUSTFLAGS="--cfg solution_exists" cargo test --features solution

// TODO: Define Book struct with the following fields:
// - title: String
// - author: String
// - isbn: String
// - is_available: bool
// Look up struct definition in Rust documentation
pub struct Book {
    pub title: String,
    pub author: String,
    pub isbn: String,
    pub is_available: bool,
}

impl Book {
    // TODO: Implement new() function to create a new Book
    // All books start as available (is_available = true)
    // Look up struct initialization and to_string() in Rust documentation
    pub fn new(title: &str, author: &str, isbn: &str) -> Self {
        Self {
            title: title.to_string(),
            author: author.to_string(),
            isbn: isbn.to_string(),
            is_available: true,
        }
    }

    pub fn get_title(&self) -> &str {
        &self.title
    }

    pub fn get_author(&self) -> &str {
        &self.author
    }

    pub fn get_isbn(&self) -> &str {
        &self.isbn
    }

    pub fn is_available(&self) -> bool {
        self.is_available
    }

    // TODO: Implement borrow_book() method
    // This should set is_available to false
    // Look up mutable struct methods in Rust documentation
    pub fn borrow_book(&mut self) {
        self.is_available = false;
    }

    // TODO: Implement return_book() method
    // This should set is_available to true
    pub fn return_book(&mut self) {
        self.is_available = true;
    }

    // TODO: Implement to_string() method
    // Format: "Title by Author (ISBN: isbn) - Available/Borrowed"
    // Use an if statement to determine status based on is_available
    // Look up string formatting in Rust documentation
    pub fn to_string(&self) -> String {
        let status = if self.is_available {
            "Available"
        } else {
            "Borrowed"
        };
        format!(
            "{} by {} (ISBN: {}) - {}",
            self.title, self.author, self.isbn, status
        )
    }
}
