use std::io;
#[cfg(test)]
mod setup;

mod destination;
mod itinerary;

use crate::destination::Destination;
use crate::itinerary::Itinerary;

/* ========================================================== */
/*                      🦀 MAIN 🦀                            */
/* ========================================================== */

fn main() {
    let mut itinerary = Itinerary::new();
    println!("Welcome to the Travel Itinerary Planner!");
    println!("Here are the available destinations:");
    println!("{}", Destination::all_to_string());

    // TODO: Add loop to get user input for destinations
    // Look up loop and user input in Rust documentation
    loop {
        println!("Where would you like to visit? (press Enter when finished)");
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let destination = input.trim().to_lowercase();

        // TODO: Add break condition when user enters empty string
        // Look up string methods and break statements in Rust documentation
        if destination.is_empty() {
            break;
        }

        // TODO: Add validation to check if destination is available
        // Look up Destination::is_available() method
        if !Destination::is_available(&destination) {
            println!("Sorry, {} is not available as a destination.", destination);
            continue;
        }

        // TODO: Add destination to itinerary if valid
        // Look up Option, if let, and method calls in Rust documentation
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
