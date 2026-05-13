#[cfg(test)]
mod setup;

const PLANETS: [&str; 5] = ["Mercury", "Venus", "Earth", "Mars", "Jupiter"];
const MOONS: [&str; 4] = ["Luna", "Phobos", "Europa", "Titan"];

fn get_first_celestial_body(bodies: &[&str]) -> Option<String> {
    // TODO: Get the first element from the array using iterator methods
    None
}

fn get_next_two_bodies(bodies: &[&str]) -> (Option<String>, Option<String>) {
    // TODO: Create an iterator and get the first two elements using .next()
    (None, None)
}

fn consume_remaining_bodies(bodies: &[&str], skip_count: usize) -> Vec<String> {
    // TODO: Skip the first 'skip_count' elements and collect the rest
    vec![]
}

fn iterate_until_found(bodies: &[&str], target: &str) -> Option<usize> {
    // TODO: Find the position of target in the array using iterator methods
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// get_first_celestial_body:
//   - Look up: iter().next(), first() shorthand
//
// get_next_two_bodies:
//   - You need a mutable iterator to call .next() twice on the same one
//   - Look up: iter(), mut iterator, .next()
//
// consume_remaining_bodies:
//   - Look up: skip(), collect()
//
// iterate_until_found:
//   - Look up: position(), find() — one gives index, the other gives the element
