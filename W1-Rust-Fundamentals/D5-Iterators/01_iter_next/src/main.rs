#[cfg(test)]
mod setup;

const PLANETS: [&str; 5] = ["Mercury", "Venus", "Earth", "Mars", "Jupiter"];
const MOONS: [&str; 4] = ["Luna", "Phobos", "Europa", "Titan"];

fn get_first_celestial_body(bodies: &[&str]) -> Option<String> {
    // TODO: Get the first element from the array using iterator methods
    // Research: Look up iterator creation and consumption methods
    None
}

fn get_next_two_bodies(bodies: &[&str]) -> (Option<String>, Option<String>) {
    // TODO: Create an iterator and get the first two elements using .next()
    // Research: How to call .next() multiple times on the same iterator
    (None, None)
}

fn consume_remaining_bodies(bodies: &[&str], skip_count: usize) -> Vec<String> {
    // TODO: Skip the first 'skip_count' elements and collect the rest
    // Research: Iterator methods for skipping elements and collecting results
    vec![]
}

fn iterate_until_found(bodies: &[&str], target: &str) -> Option<usize> {
    // TODO: Find the position of target in the array using iterator methods
    // Research: Iterator methods for finding elements and their positions
    None
}

fn main() {
    println!("=== Iterator .next() Method Practice ===");

    // Test your implementations
    let first = get_first_celestial_body(&PLANETS);
    println!("First planet: {:?}", first);

    let (first_moon, second_moon) = get_next_two_bodies(&MOONS);
    println!("First two moons: {:?}, {:?}", first_moon, second_moon);

    let remaining = consume_remaining_bodies(&PLANETS, 2);
    println!("Planets after skipping 2: {:?}", remaining);

    let position = iterate_until_found(&MOONS, "Europa");
    println!("Position of Europa: {:?}", position);
}
