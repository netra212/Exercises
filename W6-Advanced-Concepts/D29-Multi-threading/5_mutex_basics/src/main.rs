#[cfg(test)]
mod setup;

use std::sync::Mutex;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("🧸 Kids Sharing a Toy Box!\n");

    // TODO: Create a Mutex wrapping the string "Teddy Bear"
    // Research: How to create a Mutex<T> with an initial value
    let toy_box = todo!();

    // Child 1 wants to play
    {
        // TODO: Lock the mutex to get mutable access to the value
        // Research: How to use .lock().unwrap() to acquire a MutexGuard
        let mut my_turn = todo!();
        println!("👧 Child 1: Yay! I got the {}!", my_turn);
        // TODO: Modify the value by dereferencing the MutexGuard with *
        // Research: How to dereference and assign a new value
        todo!(); // Assign "Happy Teddy Bear"
        println!("👧 Child 1: I made it a {}!", my_turn);
    } // my_turn ends here - toy goes back in box!

    println!("📦 Toy is back in the box!\n");

    // Child 2's turn
    {
        // TODO: Lock the mutex again to read the modified value
        // Research: The MutexGuard automatically unlocks when it goes out of scope
        let my_turn = todo!();
        println!("👦 Child 2: Look! The teddy is {}!", my_turn);
    } // Toy goes back again

    println!("📦 Toy is back in the box again!");
    println!("\n✅ Everyone took turns nicely!");
}
