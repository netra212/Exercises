// TODO: Add the missing fields: author (String), isbn (String), is_available (bool)
pub struct Book {
    pub title: String,
    // Add more fields here
}

impl Book {
    // TODO: Initialize all fields; books start as available (is_available = true)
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
        // TODO: Return a reference to the author field
        ""
    }

    pub fn get_isbn(&self) -> &str {
        // TODO: Return a reference to the isbn field
        ""
    }

    pub fn is_available(&self) -> bool {
        // TODO: Return the is_available field
        false
    }

    // TODO: Set is_available to false
    pub fn borrow_book(&mut self) {
        // Implementation needed
    }

    // TODO: Set is_available to true
    pub fn return_book(&mut self) {
        // Implementation needed
    }

    // TODO: Return "Title by Author (ISBN: isbn) - Available" or "... - Borrowed"
    pub fn to_string(&self) -> String {
        String::new()
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// struct fields:
//   - Declare each field as `pub field_name: Type` inside the struct body
//   - Look up: struct definition, field visibility
//
// new:
//   - Convert each &str parameter to String; set is_available to true
//   - Look up: to_string, to_owned, struct initialization
//
// to_string:
//   - Use format! with a conditional for the availability status
//   - Look up: format! macro, if expressions in strings
