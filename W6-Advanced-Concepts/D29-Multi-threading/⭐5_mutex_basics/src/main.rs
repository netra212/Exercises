use std::sync::Mutex;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("🧸 Kids Sharing a Toy Box!\n");

    // Create our special toy box with a teddy bear
    let toy_box = Mutex::new("Teddy Bear");

    // Child 1 wants to play
    {
        let mut my_turn = toy_box.lock().unwrap();
        println!("👧 Child 1: Yay! I got the {}!", my_turn);
        *my_turn = "Happy Teddy Bear"; // Child 1 makes the teddy happy
        println!("👧 Child 1: I made it a {}!", my_turn);
    } // my_turn ends here - toy goes back in box!

    println!("📦 Toy is back in the box!\n");

    // Child 2's turn
    {
        let my_turn = toy_box.lock().unwrap();
        println!("👦 Child 2: Look! The teddy is {}!", my_turn);
    } // Toy goes back again

    println!("📦 Toy is back in the box again!");
    println!("\n✅ Everyone took turns nicely!");
}
