#[cfg(test)]
mod setup;

use std::sync::Mutex;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("🖨️  Network Printer - Shared Settings!\n");

    // TODO: Create a Mutex wrapping the string "Settings: Color"
    // Research: How to create a Mutex<T> with an initial value
    let printer = todo!();

    // Print Job 1
    {
        // TODO: Lock the mutex to get mutable access to the value
        // Research: How to use .lock().unwrap() to acquire a MutexGuard
        let mut config = todo!();
        println!("📄 Job 1: Current printer {}!", config);
        // TODO: Modify the value by dereferencing the MutexGuard with *
        // Research: How to dereference and assign a new value
        todo!(); // Assign "Settings: Black & White"
        println!("📄 Job 1: Changed to {}!", config);
    } // config ends here - lock released!

    println!("🔓 Printer settings unlocked!\n");

    // Print Job 2
    {
        // TODO: Lock the mutex again to read the modified value
        // Research: The MutexGuard automatically unlocks when it goes out of scope
        let config = todo!();
        println!("📄 Job 2: Found printer {}!", config);
    } // Lock released again

    println!("🔓 Printer settings unlocked again!");
    println!("\n✅ All print jobs used the printer safely!");
}
