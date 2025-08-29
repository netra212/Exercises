#[cfg(test)]
mod setup;

const BOOK_TITLES: [&str; 3] = ["The Great Gatsby", "To Kill a Mockingbird", "1984"];
const AUTHORS: [&str; 3] = ["F. Scott Fitzgerald", "Harper Lee", "George Orwell"];

fn create_book_title() -> &'static str {
    // TODO: Return a string literal for your favorite classic book
    // Research: Look up string literals and static string slices in Rust documentation
    ""
}

fn build_author_name() -> String {
    // TODO: Create a growable string with a first name, then add a last name
    // Research: String creation and modification methods in Rust
    String::new()
}

fn convert_to_string_slice(book: String) -> String {
    // TODO: Convert the String to a string slice for processing, then back to String
    // Research: String borrowing and conversion between String and &str
    book
}

fn combine_title_and_author(title: &str, author: &str) -> String {
    // TODO: Create a formatted string combining the book title and author
    // Research: String formatting and concatenation methods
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
