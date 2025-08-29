#[cfg(test)]
mod setup;

use std::rc::Rc;

// TODO: Create a Balloon struct with a color field of type String
// Research: How to define a struct in Rust
struct Balloon {
    color: String,
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("🎉 Birthday Party Balloon Story! 🎉\n");

    // TODO: Use Rc::new() to wrap the Balloon struct for shared ownership
    // Research: How Rc::new() creates a reference-counted pointer
    // Mom brings one balloon to the party
    let party_balloon = Rc::new(Balloon {
        color: String::from("Blue"),
    });

    // TODO: Use Rc::strong_count() to track how many references exist
    // Research: What Rc::strong_count() returns and why it's useful
    println!("At first, only Mom has the balloon!");
    println!("Balloon color: {}", party_balloon.color);
    println!("People holding balloon: {}\n", Rc::strong_count(&party_balloon));

    // TODO: Use Rc::clone() to create additional references to the same balloon
    // Research: How Rc::clone() differs from deep copying
    // Your friend wants to play with it
    {
        let friend_balloon = Rc::clone(&party_balloon);
        println!("Your friend got a string to the balloon!");
        println!("Balloon color: {}", friend_balloon.color);
        println!("People holding balloon: {}\n", Rc::strong_count(&party_balloon));

        // You join in too!
        let my_balloon = Rc::clone(&party_balloon);
        println!("You got a string too!");
        println!("Balloon color: {}", my_balloon.color);
        println!("People holding balloon: {}\n", Rc::strong_count(&party_balloon));

        // Friend goes home (balloon string is dropped)
        println!("Friend went home and let go of their string!");
    } // friend_balloon and my_balloon go out of scope here

    println!("People holding balloon: {}\n", Rc::strong_count(&party_balloon));

    // Only Mom still has the balloon
    println!("Now only Mom has the balloon again!");
    println!("Balloon color: {}", party_balloon.color);
    println!("People holding balloon: {}", Rc::strong_count(&party_balloon));

    println!("\n🎈 The balloon stays inflated as long as someone holds it!");
    println!("When everyone lets go, it gets cleaned up automatically.");
}
