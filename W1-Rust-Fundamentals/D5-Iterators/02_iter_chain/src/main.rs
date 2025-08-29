#[cfg(test)]
mod setup;

const PLANETS: [&str; 5] = ["Mercury", "Venus", "Earth", "Mars", "Jupiter"];
const MOONS: [&str; 4] = ["Luna", "Phobos", "Europa", "Titan"];
const ASTEROIDS: [&str; 3] = ["Ceres", "Vesta", "Pallas"];

fn combine_celestial_bodies(planets: &[&str], moons: &[&str]) -> Vec<String> {
    // TODO: Combine two arrays of celestial bodies into a single collection
    // Research: Look up iterator chaining methods in Rust documentation
    vec![]
}

fn count_total_objects(planets: &[&str], moons: &[&str]) -> usize {
    // TODO: Count total number of celestial objects without creating an intermediate collection
    // Research: Iterator methods that can count elements from chained iterators
    0
}

fn find_first_planet_or_moon(planets: &[&str], moons: &[&str]) -> Option<String> {
    // TODO: Get the first celestial body from either planets or moons
    // Hint: Chain iterators and use iterator methods to get the first element
    None
}

fn main() {
    println!("=== Celestial Body Iterator Chaining ===");

    // Test your implementations
    let combined = combine_celestial_bodies(&PLANETS, &MOONS);
    println!("Combined planets and moons: {:?}", combined);

    let total_count = count_total_objects(&PLANETS, &MOONS);
    println!("Total celestial objects: {}", total_count);

    let first = find_first_planet_or_moon(&PLANETS, &MOONS);
    println!("First celestial body: {:?}", first);
}
