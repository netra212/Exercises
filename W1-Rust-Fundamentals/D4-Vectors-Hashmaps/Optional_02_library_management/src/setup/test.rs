#[cfg(feature = "solution")]
#[path = "solution_book.rs"]
mod solution_book;

#[cfg(feature = "solution")]
#[path = "solution_library.rs"]
mod solution_library;

#[cfg(feature = "solution")]
use solution_book::Book;
#[cfg(feature = "solution")]
use solution_library::Library;

#[cfg(not(feature = "solution"))]
use crate::book::Book;
#[cfg(not(feature = "solution"))]
use crate::library::Library;

// === Book Tests ===

#[test]
fn test_book_creation() {
    let book = Book::new("The Rust Book", "Steve Klabnik", "978-1593278281");
    assert_eq!(book.get_title(), "The Rust Book");
    assert_eq!(book.get_author(), "Steve Klabnik");
    assert_eq!(book.get_isbn(), "978-1593278281");
    assert!(book.is_available());
}

#[test]
fn test_book_borrow_and_return() {
    let mut book = Book::new("Programming Rust", "Jim Blandy", "978-1492052593");
    assert!(book.is_available());

    book.borrow_book();
    assert!(!book.is_available());

    book.return_book();
    assert!(book.is_available());
}

#[test]
fn test_book_to_string() {
    let book = Book::new("Rust in Action", "Tim McNamara", "978-1617294556");
    let s = book.to_string();
    assert!(s.contains("Rust in Action"));
    assert!(s.contains("Tim McNamara"));
    assert!(s.contains("978-1617294556"));
    assert!(s.contains("Available") || s.contains("Borrowed"));
}

// === Library Tests ===

#[test]
fn test_library_creation() {
    let mut library = Library::new();
    assert_eq!(library.get_all_books().len(), 0);

    // Also test that add_book works
    library.add_book(Book::new("Test", "Author", "123"));
    assert_eq!(library.get_all_books().len(), 1);
}

#[test]
fn test_library_add_book() {
    let mut library = Library::new();
    library.add_book(Book::new("Test Book", "Test Author", "123"));
    assert_eq!(library.get_all_books().len(), 1);
    assert!(library.is_book_available("123"));
}

#[test]
fn test_library_find_book() {
    let mut library = Library::new();
    library.add_book(Book::new("Test Book", "Test Author", "123"));

    let found = library.find_book_by_isbn("123");
    assert!(found.is_some());
    assert_eq!(found.unwrap().get_isbn(), "123");

    let not_found = library.find_book_by_isbn("999");
    assert!(not_found.is_none());
}

#[test]
fn test_library_book_availability() {
    let mut library = Library::new();
    library.add_book(Book::new("Test Book", "Test Author", "123"));

    assert!(library.is_book_available("123"));
    assert!(!library.is_book_available("999"));
}

#[test]
fn test_library_borrow_book() {
    let mut library = Library::new();
    library.add_book(Book::new("Test Book", "Test Author", "123"));

    let success = library.borrow_book("Alice", "123");
    assert!(success);
    assert!(!library.is_book_available("123"));

    // Try to borrow again - should fail
    let fail = library.borrow_book("Bob", "123");
    assert!(!fail);
}

#[test]
fn test_library_return_book() {
    let mut library = Library::new();
    library.add_book(Book::new("Test Book", "Test Author", "123"));

    library.borrow_book("Alice", "123");
    assert!(!library.is_book_available("123"));

    let success = library.return_book("Alice", "123");
    assert!(success);
    assert!(library.is_book_available("123"));
}

#[test]
fn test_library_get_books_by_author() {
    let mut library = Library::new();
    library.add_book(Book::new("Book 1", "Author A", "111"));
    library.add_book(Book::new("Book 2", "Author A", "222"));
    library.add_book(Book::new("Book 3", "Author B", "333"));

    let books = library.get_books_by_author("Author A");
    assert_eq!(books.len(), 2);

    let no_books = library.get_books_by_author("Author C");
    assert_eq!(no_books.len(), 0);
}

#[test]
fn test_library_get_borrowed_books() {
    let mut library = Library::new();
    library.add_book(Book::new("Book 1", "Author A", "111"));
    library.add_book(Book::new("Book 2", "Author B", "222"));
    library.add_book(Book::new("Book 3", "Author C", "333"));

    assert_eq!(library.get_borrowed_books().len(), 0);

    library.borrow_book("Alice", "111");
    library.borrow_book("Bob", "222");

    let borrowed = library.get_borrowed_books();
    assert_eq!(borrowed.len(), 2);
}

#[test]
fn test_library_get_borrower_books() {
    let mut library = Library::new();
    library.add_book(Book::new("Book 1", "Author A", "111"));
    library.add_book(Book::new("Book 2", "Author B", "222"));

    library.borrow_book("Alice", "111");
    library.borrow_book("Alice", "222");

    let alice_books = library.get_borrower_books("Alice");
    assert_eq!(alice_books.len(), 2);
    assert!(alice_books.contains(&"111".to_string()));
    assert!(alice_books.contains(&"222".to_string()));

    let bob_books = library.get_borrower_books("Bob");
    assert_eq!(bob_books.len(), 0);
}

#[test]
fn test_library_multiple_borrowers() {
    let mut library = Library::new();
    library.add_book(Book::new("Book 1", "Author A", "111"));
    library.add_book(Book::new("Book 2", "Author B", "222"));
    library.add_book(Book::new("Book 3", "Author C", "333"));

    library.borrow_book("Alice", "111");
    library.borrow_book("Bob", "222");
    library.borrow_book("Alice", "333");

    assert_eq!(library.get_borrower_books("Alice").len(), 2);
    assert_eq!(library.get_borrower_books("Bob").len(), 1);
    assert!(!library.is_book_available("111"));
    assert!(!library.is_book_available("222"));
    assert!(!library.is_book_available("333"));

    library.return_book("Alice", "111");
    assert!(library.is_book_available("111"));
    assert_eq!(library.get_borrower_books("Alice").len(), 1);
}

// === Source Code Pattern Tests ===

#[test]
fn test_book_has_struct_fields() {
    let source_code = get_book_source();
    assert!(source_code.contains("struct Book"), "Should define Book struct");
    assert!(source_code.contains("pub title: String"), "Should have title field");
    assert!(source_code.contains("pub author: String"), "Should have author field");
    assert!(source_code.contains("pub isbn: String"), "Should have isbn field");
    assert!(source_code.contains("pub is_available: bool"), "Should have is_available field");
}

#[test]
fn test_library_has_vec() {
    let source_code = get_library_source();
    assert!(
        source_code.contains("books: Vec<Book>") || source_code.contains("books : Vec<Book>"),
        "Should use Vec<Book> to store books"
    );
    // Also check that struct is complete with all fields
    assert!(
        source_code.contains("borrowers:") || source_code.contains("borrowers :"),
        "Library struct should also have borrowers field"
    );
    assert!(
        source_code.contains("available_isbns:") || source_code.contains("available_isbns :"),
        "Library struct should also have available_isbns field"
    );
}

#[test]
fn test_library_has_hashmap() {
    let source_code = get_library_source();
    assert!(
        source_code.contains("borrowers: HashMap<String, Vec<String>>") ||
        source_code.contains("borrowers : HashMap<String, Vec<String>>"),
        "Should use HashMap<String, Vec<String>> for borrowers"
    );
}

#[test]
fn test_library_has_hashset() {
    let source_code = get_library_source();
    assert!(
        source_code.contains("available_isbns: HashSet<String>") ||
        source_code.contains("available_isbns : HashSet<String>"),
        "Should use HashSet<String> for available ISBNs"
    );
}

fn get_book_source() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution_book.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../book.rs")
    }
}

fn get_library_source() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution_library.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../library.rs")
    }
}

