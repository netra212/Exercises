#[cfg(test)]
mod setup;

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn run_shared_toy_box() {
    println!("🧸 Multiple Kids Sharing a Toy Box!\n");

    // TODO: Wrap shared data in Arc::new(Mutex::new())
    // Research: Why do we need both Arc and Mutex? What does each provide?
    let toy_box = "Teddy Bear";
    let mut handles = vec![];

    // Each kid wants to play
    for kid_number in 1..=3 {
        // TODO: Use Arc::clone() to create a reference for this thread
        // Research: What's the difference between Arc::clone() and .clone()?
        let my_toy_box = toy_box;

        let handle = thread::spawn(move || {
            // TODO: Acquire the mutex lock with .lock().unwrap()
            // Research: What happens if another thread holds the lock?
            let mut my_turn = my_toy_box;

            println!("👧 Kid {}: Yay! I got the {}!", kid_number, my_turn);

            // Kid plays with toy for a while
            thread::sleep(Duration::from_millis(100));

            // TODO: Use dereference operator (*) to modify the locked data
            // Research: Why do we need to dereference to modify the value?
            // *my_turn = "Happy Teddy Bear";

            println!("👧 Kid {}: I made it a {}!", kid_number, my_turn);

            // When my_turn is dropped here, the toy goes back in the box!
        });

        handles.push(handle);
    }

    // Wait for all kids to finish playing
    for handle in handles {
        handle.join().unwrap();
    }

    println!("\n✅ All kids finished playing!");
}

fn increment_counter() -> i32 {
    // TODO: Create a thread-safe counter using Arc<Mutex<i32>>
    let counter = 0;
    let mut handles = vec![];

    for _ in 0..10 {
        // TODO: Clone the Arc for each thread
        let counter = counter;
        let handle = thread::spawn(move || {
            // TODO: Lock the mutex and increment the counter
            let mut num = counter;
            // *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    // TODO: Return the final counter value
    let final_count = counter;
    final_count
}

fn main() {
    run_shared_toy_box();
}
