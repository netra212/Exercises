#[cfg(test)]
mod setup;

const PLANETS: [&str; 5] = ["Mercury", "Venus", "Earth", "Mars", "Jupiter"];
const MOONS: [&str; 4] = ["Luna", "Phobos", "Europa", "Titan"];
const ASTEROIDS: [&str; 3] = ["Ceres", "Vesta", "Pallas"];

fn combine_celestial_bodies(planets: &[&str], moons: &[&str]) -> Vec<String> {
    // TODO: Combine two arrays of celestial bodies into a single collection
    vec![]
}

fn count_total_objects(planets: &[&str], moons: &[&str]) -> usize {
    // TODO: Count total number of celestial objects without creating an intermediate collection
    0
}

fn find_first_planet_or_moon(planets: &[&str], moons: &[&str]) -> Option<String> {
    // TODO: Get the first celestial body from either planets or moons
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// combine_celestial_bodies:
//   - Look up: chain(), collect()
//
// count_total_objects:
//   - Chain then count without materializing a Vec
//   - Look up: chain(), count()
//
// find_first_planet_or_moon:
//   - Look up: chain(), next() or first()
