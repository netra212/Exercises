#[cfg(test)]
mod setup;

use std::rc::Rc;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    // TODO: Create a red balloon wrapped in Rc (Reference Counted pointer)
    // Research: Rc::new() to create a reference-counted smart pointer
    let balloon = Rc::new("Red Balloon");

    println!("Original balloon: {}", balloon);
    // TODO: Print the reference count using Rc::strong_count()
    // Research: Rc::strong_count() returns the number of strong references
    println!("Reference count: {}\n", Rc::strong_count(&balloon));

    // TODO: Share the balloon with your sister using Rc::clone()
    // Research: Rc::clone() creates a new reference without copying the data
    let sister_balloon = Rc::clone(&balloon);
    println!("Sister now has the balloon: {}", sister_balloon);
    println!("Reference count: {}\n", Rc::strong_count(&balloon));

    // TODO: Share the balloon with your brother using Rc::clone()
    let brother_balloon = Rc::clone(&balloon);
    println!("Brother now has the balloon: {}", brother_balloon);
    println!("Reference count: {}\n", Rc::strong_count(&balloon));

    // Everyone can see the same balloon!
    println!("--- Everyone looks at their balloon ---");
    println!("You see: {}", balloon);
    println!("Sister sees: {}", sister_balloon);
    println!("Brother sees: {}", brother_balloon);

    // How many people are holding strings to the balloon?
    println!("\nTotal number of references to the balloon: {}",
             Rc::strong_count(&balloon));

    // TODO: Drop sister's reference and observe the count decrease
    // Research: drop() explicitly drops a value and decreases reference count
    drop(sister_balloon);
    println!("\nSister let go! References remaining: {}",
             Rc::strong_count(&balloon));

    // TODO: Drop brother's reference
    drop(brother_balloon);
    println!("Brother let go! References remaining: {}",
             Rc::strong_count(&balloon));

    println!("\n--- But nobody can pop (modify) it! 🚫 ---");
    // TODO: Understand that Rc provides immutable shared access only
    // Research: Rc allows multiple readers but no writers (immutable by default)
    // This would NOT work:
    // balloon.push('X');  // ❌ Error: cannot borrow as mutable
    println!("Rc only allows reading, not modifying!");
    println!("Everyone can look, but nobody can change it.");

    // The balloon will be automatically freed when the last reference is dropped
}
