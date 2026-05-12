use std::rc::Rc;

struct Balloon {
    color: String,
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("🎉 Birthday Party Balloon Story! 🎉\n");

    // Mom brings one balloon to the party
    let party_balloon = Rc::new(Balloon {
        color: String::from("Blue"),
    });

    println!("At first, only Mom has the balloon!");
    println!("Balloon color: {}", party_balloon.color);
    println!("People holding balloon: {}\n", Rc::strong_count(&party_balloon));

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
