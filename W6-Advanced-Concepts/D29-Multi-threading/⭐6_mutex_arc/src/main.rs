use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("🧸 Multiple Kids Sharing a Toy Box!\n");

    // Create a toy box that can be shared between kids (threads)
    let toy_box = Arc::new(Mutex::new("Teddy Bear"));
    let mut handles = vec![];

    // Each kid wants to play
    for kid_number in 1..=3 {
        let my_toy_box = Arc::clone(&toy_box);

        let handle = thread::spawn(move || {
            // Kid tries to get the toy
            let mut my_turn = my_toy_box.lock().unwrap();

            println!("👧 Kid {}: Yay! I got the {}!", kid_number, my_turn);

            // Kid plays with toy for a while
            thread::sleep(Duration::from_secs(1));

            // Kid makes the toy happy
            *my_turn = "Happy Teddy Bear";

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
