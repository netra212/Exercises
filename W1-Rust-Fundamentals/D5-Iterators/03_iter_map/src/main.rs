#[cfg(test)]
mod setup;

const PLANETS: [&str; 5] = ["Mercury", "Venus", "Earth", "Mars", "Jupiter"];
const DISTANCES: [u32; 5] = [58, 108, 150, 228, 778]; // Million km from sun

fn transform_to_uppercase(names: &[&str]) -> Vec<String> {
    // TODO: Transform each string in the array to uppercase
    vec![]
}

fn add_prefix_to_names(names: &[&str], prefix: &str) -> Vec<String> {
    // TODO: Add a prefix to each planet name (e.g., "Planet Mars")
    vec![]
}

fn convert_distances_to_au(distances_km: &[u32]) -> Vec<f64> {
    // TODO: Convert distances from million km to Astronomical Units (AU) — 1 AU = 150 million km
    vec![]
}

fn create_planet_info(names: &[&str], distances: &[u32]) -> Vec<String> {
    // TODO: Combine planet names and distances into formatted strings like "Mars is 228 million km from the sun"
    vec![]
}

fn main() {
    println!("=== Iterator .map() Transformations ===");

    // Test your implementations
    let uppercase = transform_to_uppercase(&PLANETS);
    println!("Uppercase planets: {:?}", uppercase);

    let prefixed = add_prefix_to_names(&PLANETS, "Planet");
    println!("Prefixed names: {:?}", prefixed);

    let au_distances = convert_distances_to_au(&DISTANCES);
    println!("Distances in AU: {:?}", au_distances);

    let planet_info = create_planet_info(&PLANETS, &DISTANCES);
    println!("Planet information:");
    for info in planet_info {
        println!("  {}", info);
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// transform_to_uppercase:
//   - Look up: map(), to_uppercase(), collect()
//
// add_prefix_to_names:
//   - Look up: map(), format!, collect()
//
// convert_distances_to_au:
//   - Cast or convert the u32 to f64 before dividing
//   - Look up: map(), as f64, collect()
//
// create_planet_info:
//   - You need to iterate two slices together
//   - Look up: zip(), map(), format!, collect()
