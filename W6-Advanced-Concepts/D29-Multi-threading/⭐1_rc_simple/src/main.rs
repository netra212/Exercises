use std::rc::Rc;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    // Create a red balloon wrapped in Rc (Reference Counted pointer)
    let balloon = Rc::new("Red Balloon");

    println!("Original balloon: {}", balloon);
    println!("Reference count: {}\n", Rc::strong_count(&balloon));

    // Share the balloon with your sister
    let sister_balloon = Rc::clone(&balloon);
    println!("Sister now has the balloon: {}", sister_balloon);
    println!("Reference count: {}\n", Rc::strong_count(&balloon));

    // Share the balloon with your brother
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

    // When variables go out of scope, the reference count decreases
    drop(sister_balloon);
    println!("\nSister let go! References remaining: {}",
             Rc::strong_count(&balloon));

    drop(brother_balloon);
    println!("Brother let go! References remaining: {}",
             Rc::strong_count(&balloon));

    println!("\n--- But nobody can pop (modify) it! 🚫 ---");
    // Rc provides immutable shared access
    // This would NOT work:
    // balloon.push('X');  // ❌ Error: cannot borrow as mutable
    println!("Rc only allows reading, not modifying!");
    println!("Everyone can look, but nobody can change it.");

    // The balloon will be automatically freed when the last reference is dropped
}
