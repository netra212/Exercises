#[cfg(test)]
mod setup;

use std::rc::Rc;

// TODO: define a Document struct with a title: String field
struct Document {
    title: String,
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("📄 Team Document Sharing! 📄\n");

    // TODO: wrap the Document in Rc::new() for shared ownership
    let team_document = Rc::new(Document {
        title: String::from("Project Requirements v1.0"),
    });

    // TODO: print Rc::strong_count() to track how many references exist
    println!("At first, only the PM has the document!");
    println!("Document: {}", team_document.title);
    println!("Active readers: {}\n", Rc::strong_count(&team_document));

    // TODO: use Rc::clone() to hand out references to Alice and Bob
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// Rc with a struct:
//   - Access struct fields through the Rc just like a regular reference
//   - Look up: std::rc::Rc, Rc::clone, Rc::strong_count, block scoping to drop refs
