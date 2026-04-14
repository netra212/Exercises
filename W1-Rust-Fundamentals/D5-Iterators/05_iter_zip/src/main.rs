#[cfg(test)]
mod setup;

const PLANETS: [&str; 5] = ["Mercury", "Venus", "Earth", "Mars", "Jupiter"];
const DISTANCES: [u32; 5] = [58, 108, 150, 228, 778]; // Million km from sun

fn combine_planet_distances(names: &[&str], distances: &[u32]) -> Vec<(String, u32)> {
    // TODO: Combine planet names with their distances using parallel iteration
    vec![]
}

fn find_planets_within_range(names: &[&str], distances: &[u32], min_dist: u32, max_dist: u32) -> Vec<String> {
    // TODO: Filter planets based on distance range using zipped iterators
    vec![]
}

fn main() {
    println!("=== Iterator .zip() Parallel Processing ===");

    // Test your implementations
    let planet_distances = combine_planet_distances(&PLANETS, &DISTANCES);
    println!("Planet distances: {:?}", planet_distances);

    let inner_planets = find_planets_within_range(&PLANETS, &DISTANCES, 50, 200);
    println!("Inner planets (50-200M km): {:?}", inner_planets);
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// combine_planet_distances:
//   - Look up: zip(), map(), collect()
//
// find_planets_within_range:
//   - zip the two slices, then filter by distance range, then extract just the name
//   - Look up: zip(), filter(), map(), collect()
}
