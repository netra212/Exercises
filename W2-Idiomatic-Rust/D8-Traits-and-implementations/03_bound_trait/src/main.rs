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
    item
}

fn compare_and_display<T>(item1: T, item2: T) -> bool {
    // TODO: Compare two items and display the result, return if they're equal
    false
}

fn process_collection<T>(items: Vec<T>) -> Vec<T> {
    // TODO: Print each item, clone the collection, and return the cloned collection
    items
}

fn find_and_display<T>(items: Vec<T>, target: T) -> Option<T> {
    // TODO: Find an item in the collection and display the search process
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// print_and_clone:
//   - The type T already has Debug + Clone bounds (add them to the signature)
//   - Use println!("{:?}", item); then return item.clone()
//   - Look up: trait bounds on generic functions, Debug formatting, Clone
//
// compare_and_display:
//   - Add Debug + PartialEq bounds; use == to compare and println! to display
//   - Look up: PartialEq trait, multiple trait bounds with +
//
// process_collection:
//   - Add Debug + Clone bounds; iterate with for, print each item, then return items.clone()
//   - Look up: for loops over Vec, Clone for Vec
//
// find_and_display:
//   - Add Debug + PartialEq bounds; use iter().find() with == comparison
//   - Clone the found item before returning
//   - Look up: Iterator::find(), cloned()
