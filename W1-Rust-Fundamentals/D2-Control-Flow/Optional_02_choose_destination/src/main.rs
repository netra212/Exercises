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

    loop {
        println!("Where would you like to visit? (press Enter when finished)");
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let destination = input.trim().to_lowercase();

        // TODO: Break when the user submits an empty string
        if destination.is_empty() {
            break;
        }

        // TODO: Skip unavailable destinations with a helpful message
        if !Destination::is_available(&destination) {
            println!("Sorry, {} is not available as a destination.", destination);
            continue;
        }

        // TODO: Add the destination to the itinerary if it resolves to a valid Destination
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
