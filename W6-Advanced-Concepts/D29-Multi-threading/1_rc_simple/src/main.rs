#[cfg(test)]
mod setup;

use std::rc::Rc;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    // TODO: Create a shared document wrapped in Rc (Reference Counted pointer)
    // Research: Rc::new() to create a reference-counted smart pointer
    let document = Rc::new("📄 Project Requirements v1.0");

    println!("Original document: {}", document);
    // TODO: Print the reference count using Rc::strong_count()
    // Research: Rc::strong_count() returns the number of strong references
    println!("Active readers: {}\n", Rc::strong_count(&document));

    // TODO: Share the document with Alice using Rc::clone()
    // Research: Rc::clone() creates a new reference without copying the data
    let alice_view = Rc::clone(&document);
    println!("Alice is now viewing: {}", alice_view);
    println!("Active readers: {}\n", Rc::strong_count(&document));

    // TODO: Share the document with Bob using Rc::clone()
    let bob_view = Rc::clone(&document);
    println!("Bob is now viewing: {}", bob_view);
    println!("Active readers: {}\n", Rc::strong_count(&document));

    // Everyone can read the same document!
    println!("--- All team members reading the document ---");
    println!("You read: {}", document);
    println!("Alice reads: {}", alice_view);
    println!("Bob reads: {}", bob_view);

    // How many people are currently viewing the document?
    println!("\nTotal active readers: {}",
             Rc::strong_count(&document));

    // TODO: Drop Alice's reference and observe the count decrease
    // Research: drop() explicitly drops a value and decreases reference count
    drop(alice_view);
    println!("\nAlice finished reading! Active readers: {}",
             Rc::strong_count(&document));

    // TODO: Drop Bob's reference
    drop(bob_view);
    println!("Bob finished reading! Active readers: {}",
             Rc::strong_count(&document));

    println!("\n--- But nobody can edit it! 🚫 ---");
    // TODO: Understand that Rc provides immutable shared access only
    // Research: Rc allows multiple readers but no writers (immutable by default)
    // This would NOT work:
    // document.push_str(" - EDITED");  // ❌ Error: cannot borrow as mutable
    println!("Rc only allows reading, not editing!");
    println!("Everyone can read, but nobody can modify the document.");

    // The document will be automatically freed when the last reference is dropped
}
