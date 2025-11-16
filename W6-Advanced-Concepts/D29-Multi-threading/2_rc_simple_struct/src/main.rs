#[cfg(test)]
mod setup;

use std::rc::Rc;

// TODO: Create a Document struct with a title field of type String
// Research: How to define a struct in Rust
struct Document {
    title: String,
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("📄 Team Document Sharing! 📄\n");

    // TODO: Use Rc::new() to wrap the Document struct for shared ownership
    // Research: How Rc::new() creates a reference-counted pointer
    // The project manager creates the requirements document
    let team_document = Rc::new(Document {
        title: String::from("Project Requirements v1.0"),
    });

    // TODO: Use Rc::strong_count() to track how many references exist
    // Research: What Rc::strong_count() returns and why it's useful
    println!("At first, only the PM has the document!");
    println!("Document: {}", team_document.title);
    println!("Active readers: {}\n", Rc::strong_count(&team_document));

    // TODO: Use Rc::clone() to create additional references to the same document
    // Research: How Rc::clone() differs from deep copying
    // Alice needs to review it
    {
        let alice_copy = Rc::clone(&team_document);
        println!("Alice is now reviewing the document!");
        println!("Document: {}", alice_copy.title);
        println!("Active readers: {}\n", Rc::strong_count(&team_document));

        // Bob joins the review too!
        let bob_copy = Rc::clone(&team_document);
        println!("Bob joined the review!");
        println!("Document: {}", bob_copy.title);
        println!("Active readers: {}\n", Rc::strong_count(&team_document));

        // Alice finishes her review (her reference is dropped)
        println!("Alice finished her review and closed the document!");
    } // alice_copy and bob_copy go out of scope here

    println!("Active readers: {}\n", Rc::strong_count(&team_document));

    // Only the PM still has the document
    println!("Now only the PM has the document again!");
    println!("Document: {}", team_document.title);
    println!("Active readers: {}", Rc::strong_count(&team_document));

    println!("\n📋 The document exists as long as someone is reading it!");
    println!("When everyone closes it, the memory is freed automatically.");
}
