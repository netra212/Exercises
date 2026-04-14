#[cfg(test)]
mod setup;

const BOOK_TITLES: [&str; 3] = ["The Great Gatsby", "To Kill a Mockingbird", "1984"];
const AUTHORS: [&str; 3] = ["F. Scott Fitzgerald", "Harper Lee", "George Orwell"];

fn create_book_title() -> &'static str {
    // TODO: Return a string literal (&'static str) for a classic book title
    ""
}

fn build_author_name() -> String {
    // TODO: Create a String, then push a last name onto it to form a full name
    String::new()
}

fn convert_to_string_slice(book: String) -> String {
    // TODO: Borrow the String as a &str for some processing, then return it as-is
    book
}

fn combine_title_and_author(title: &str, author: &str) -> String {
    // TODO: Return a formatted string combining title and author
    String::new()
}

fn main() {
    println!("=== Book Library String Demo ===");

    // Test your implementations
    let title = create_book_title();
    println!("Selected book: {}", title);

    let author = build_author_name();
    println!("Author name: {}", author);

    let processed = convert_to_string_slice(author.clone());
    println!("Processed: {}", processed);

    let book_info = combine_title_and_author(title, &author);
    println!("Book info: {}", book_info);
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// create_book_title:
//   - String literals are `&'static str`; just return one directly
//   - Look up: string literals, static lifetime
//
// build_author_name:
//   - String::new() gives an empty growable string; push_str appends to it
//   - Look up: String::push_str, String::new
//
// combine_title_and_author:
//   - String slices (&str) can be combined with format!
//   - Look up: format! macro, string concatenation
