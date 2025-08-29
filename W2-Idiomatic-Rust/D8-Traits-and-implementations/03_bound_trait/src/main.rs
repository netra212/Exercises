#[cfg(test)]
mod setup;

use std::fmt::Debug;

#[derive(Debug, Clone, PartialEq)]
pub struct Person {
    pub name: String,
    pub age: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Book {
    pub title: String,
    pub pages: u32,
}

fn print_and_clone<T>(item: T) -> T {
    // TODO: Print the item using Debug formatting and return a clone
    // Research: Multiple trait bounds and how to use them
    item
}

fn compare_and_display<T>(item1: T, item2: T) -> bool {
    // TODO: Compare two items and display the result, return if they're equal
    // Research: PartialEq trait and multiple trait bounds
    false
}

fn process_collection<T>(items: Vec<T>) -> Vec<T> {
    // TODO: Print each item, clone the collection, and return the cloned collection
    // Research: Working with generic collections and trait bounds
    items
}

fn find_and_display<T>(items: Vec<T>, target: T) -> Option<T> {
    // TODO: Find an item in the collection and display the search process
    // Research: Using trait bounds with Option and collection searching
    None
}

fn main() {
    println!("=== Generic Functions with Trait Bounds ===");

    let person1 = Person { name: "Alice".to_string(), age: 30 };
    let person2 = Person { name: "Bob".to_string(), age: 25 };

    let book1 = Book { title: "Rust Programming".to_string(), pages: 500 };
    let book2 = Book { title: "Rust Programming".to_string(), pages: 500 };

    // Test print_and_clone
    let cloned_person = print_and_clone(person1.clone());
    let cloned_book = print_and_clone(book1.clone());

    // Test compare_and_display
    compare_and_display(person1.clone(), person2.clone());
    compare_and_display(book1.clone(), book2.clone());

    // Test process_collection
    let people = vec![person1.clone(), person2.clone()];
    let processed_people = process_collection(people);

    // Test find_and_display
    let books = vec![book1.clone(), book2.clone()];
    find_and_display(books, book1.clone());
}
