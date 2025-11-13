#[cfg(test)]
mod setup;

mod book;
mod library;

use book::Book;
use library::Library;
use std::io::{self, Write};

/* ========================================================== */
/*                      🦀 MAIN 🦀                            */
/* ========================================================== */

fn main() {
    let mut library = Library::new();

    // Add some initial books to the library
    library.add_book(Book::new("The Rust Programming Language", "Steve Klabnik", "978-1593278281"));
    library.add_book(Book::new("Programming Rust", "Jim Blandy", "978-1492052593"));
    library.add_book(Book::new("Rust in Action", "Tim McNamara", "978-1617294556"));
    library.add_book(Book::new("Zero To Production In Rust", "Luca Palmieri", "978-B0BHLDMFDQ"));

    println!("=== Library Management System ===\n");

    loop {
        println!("\nWhat would you like to do?");
        println!("1. List all books");
        println!("2. Search books by author");
        println!("3. Borrow a book");
        println!("4. Return a book");
        println!("5. View borrowed books");
        println!("6. Exit");
        print!("> ");
        io::stdout().flush().unwrap();

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();
        let choice = choice.trim();

        match choice {
            "1" => list_all_books(&library),
            "2" => search_by_author(&library),
            "3" => borrow_book(&mut library),
            "4" => return_book(&mut library),
            "5" => view_borrowed_books(&library),
            "6" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice. Please try again."),
        }
    }
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

fn list_all_books(library: &Library) {
    println!("\n=== All Books ===");
    for book in library.get_all_books() {
        println!("{}", book.to_string());
    }
}

fn search_by_author(library: &Library) {
    print!("Enter author name: ");
    io::stdout().flush().unwrap();
    let mut author = String::new();
    io::stdin().read_line(&mut author).unwrap();
    let author = author.trim();

    let books = library.get_books_by_author(author);
    if books.is_empty() {
        println!("No books found by author: {}", author);
    } else {
        println!("\nBooks by {}:", author);
        for book in books {
            println!("{}", book.to_string());
        }
    }
}

fn borrow_book(library: &mut Library) {
    print!("Enter your name: ");
    io::stdout().flush().unwrap();
    let mut name = String::new();
    io::stdin().read_line(&mut name).unwrap();
    let name = name.trim();

    print!("Enter ISBN of book to borrow: ");
    io::stdout().flush().unwrap();
    let mut isbn = String::new();
    io::stdin().read_line(&mut isbn).unwrap();
    let isbn = isbn.trim();

    if library.borrow_book(name, isbn) {
        println!("Book borrowed successfully!");
    } else {
        println!("Sorry, this book is not available.");
    }
}

fn return_book(library: &mut Library) {
    print!("Enter your name: ");
    io::stdout().flush().unwrap();
    let mut name = String::new();
    io::stdin().read_line(&mut name).unwrap();
    let name = name.trim();

    print!("Enter ISBN of book to return: ");
    io::stdout().flush().unwrap();
    let mut isbn = String::new();
    io::stdin().read_line(&mut isbn).unwrap();
    let isbn = isbn.trim();

    if library.return_book(name, isbn) {
        println!("Book returned successfully!");
    } else {
        println!("Could not return book. Please check the ISBN.");
    }
}

fn view_borrowed_books(library: &Library) {
    let borrowed = library.get_borrowed_books();
    if borrowed.is_empty() {
        println!("\nNo books are currently borrowed.");
    } else {
        println!("\n=== Borrowed Books ===");
        for book in borrowed {
            println!("{}", book.to_string());
        }
    }
}
