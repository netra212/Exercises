#[cfg(test)]
mod setup;

use std::rc::Rc;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    // TODO: wrap the document string in Rc::new() for shared ownership
    let document = Rc::new("📄 Project Requirements v1.0");

    println!("Original document: {}", document);
    // TODO: print reference count with Rc::strong_count()
    println!("Active readers: {}\n", Rc::strong_count(&document));

    // TODO: create alice_view with Rc::clone()
    let alice_view = Rc::clone(&document);
    println!("Alice is now viewing: {}", alice_view);
    println!("Active readers: {}\n", Rc::strong_count(&document));

    // TODO: create bob_view with Rc::clone()
    let bob_view = Rc::clone(&document);
    println!("Bob is now viewing: {}", bob_view);
    println!("Active readers: {}\n", Rc::strong_count(&document));

    println!("--- All team members reading the document ---");
    println!("You read: {}", document);
    println!("Alice reads: {}", alice_view);
    println!("Bob reads: {}", bob_view);

    println!("\nTotal active readers: {}",
             Rc::strong_count(&document));

    // TODO: drop alice_view and bob_view, observing the count decrease
    drop(alice_view);
    println!("\nAlice finished reading! Active readers: {}",
             Rc::strong_count(&document));

    drop(bob_view);
    println!("Bob finished reading! Active readers: {}",
             Rc::strong_count(&document));

    println!("\n--- But nobody can edit it! 🚫 ---");
    // Note: Rc only allows shared immutable access — you cannot borrow as mutable
    println!("Rc only allows reading, not editing!");
    println!("Everyone can read, but nobody can modify the document.");
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// Rc basics:
//   - Rc::clone() bumps the reference count without copying data
//   - drop() decrements the count; memory is freed when it reaches zero
//   - Look up: std::rc::Rc, Rc::strong_count, Rc::clone
