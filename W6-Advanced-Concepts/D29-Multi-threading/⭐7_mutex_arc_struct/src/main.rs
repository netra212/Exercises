use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug)]
struct ToyBox {
    toy_name: String,
    times_played: i32,
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("🧸 Kids Playing with a Fancy Toy Box!\n");

    // Create a fancy toy box
    let toy_box = Arc::new(Mutex::new(ToyBox {
        toy_name: "New Teddy".to_string(),
        times_played: 0,
    }));

    let mut kids = vec![];

    // Let 5 kids play
    for kid_id in 1..=5 {
        let my_toy_box = Arc::clone(&toy_box);

        let kid = thread::spawn(move || {
            // Kid's turn to play!
            let mut my_turn = my_toy_box.lock().unwrap();

            println!("👧 Kid {}: It's my turn to play!", kid_id);

            // Play with toy
            my_turn.times_played += 1;
            my_turn.toy_name = format!("Happy Teddy (played {} times)", my_turn.times_played);

            println!("👧 Kid {}: Now the toy is: {:?}", kid_id, my_turn);

            // my_turn is dropped here - toy goes back in box!
        });

        kids.push(kid);
    }

    // Wait for all kids to finish
    for kid in kids {
        kid.join().unwrap();
    }

    // Let's see how many times the toy was played with
    let final_toy = toy_box.lock().unwrap();
    println!("\n📊 End of day toy status: {:?}", *final_toy);
}
