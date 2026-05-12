#[cfg(test)]
mod setup;

const PLANET_DISTANCES: [u32; 5] = [58, 108, 150, 228, 778]; // Million km from sun

fn sum_all_distances(distances: &[u32]) -> u32 {
    // TODO: Sum all planetary distances using fold
    0
}

fn count_planets_beyond_distance(distances: &[u32], threshold: u32) -> usize {
    // TODO: Count how many planets are beyond the threshold distance using fold
    0
}

fn main() {
    println!("=== Iterator .fold() Accumulations ===");

    // Test your implementations
    let total_distance = sum_all_distances(&PLANET_DISTANCES);
    println!("Total distance of all planets: {} million km", total_distance);

    let distant_count = count_planets_beyond_distance(&PLANET_DISTANCES, 200);
    println!("Planets beyond 200 million km: {}", distant_count);
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// sum_all_distances:
//   - fold takes an initial accumulator and a closure: (acc, x) => acc + x
//   - Look up: fold(), also consider sum() as a simpler alternative
//
// count_planets_beyond_distance:
//   - Use fold with a usize accumulator, increment conditionally
//   - Look up: fold(), also consider filter().count() as an alternative
