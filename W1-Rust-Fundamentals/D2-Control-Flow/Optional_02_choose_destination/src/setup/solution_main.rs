// * 🧪 RUSTFLAGS="--cfg solution_exists" cargo test --features solution

use std::io;

mod solution_destination;
mod solution_itinerary;

use solution_destination::Destination;
use solution_itinerary::Itinerary;

/* ========================================================== */
/*                      🦀 MAIN 🦀                            */
/* ========================================================== */

fn main() {
    let mut itinerary = Itinerary::new();
    println!("Welcome to the Travel Itinerary Planner!");
    println!("Here are the available destinations:");
    println!("{}", Destination::all_to_string());

    loop {
        println!("Where would you like to visit? (press Enter when finished)");
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let destination = input.trim().to_lowercase();
        if destination.is_empty() {
            break;
        }

        // Check if destination is available first
        if !Destination::is_available(&destination) {
            println!("Sorry, {} is not available as a destination.", destination);
            continue;
        }

        if let Some(dest) = Destination::from_name(&destination) {
            itinerary.add_destination(&destination);
            println!("{} added to your itinerary!", dest.display_name());
            println!("This destination costs: {}", dest.to_string());
        }
    }

    if itinerary.is_empty() {
        println!("Your itinerary is empty. Goodbye!");
        return;
    }

    println!("\nYour travel itinerary:");
    println!("{}", itinerary.to_string());

    // Display all destinations in the itinerary
    println!("\nYour destinations:");
    for dest_name in itinerary.get_destinations() {
        if let Some(dest) = Destination::from_name(dest_name) {
            println!("- {}", dest.to_string());
        }
    }

    let total = itinerary.total_cost(&Destination::get_destinations());
    println!("Total estimated cost: {}€", total);
}
