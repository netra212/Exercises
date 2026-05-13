#[cfg(test)]
mod setup;

fn main() {
    // TODO: Create an array called 'cities' with these 3 cities: "Tokyo", "London", "Sydney"
    let cities = ["PLACEHOLDER1", "PLACEHOLDER2", "PLACEHOLDER3"];

    // Print each city using indexing
    println!("First city: {}", cities[0]);
    println!("Second city: {}", cities[1]);
    println!("Third city: {}", cities[2]);

    // TODO: Print the total number of cities using the appropriate array method
    println!("Total cities: {}", cities.len());
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// cities array:
//   - Arrays have a fixed size and are declared with `[T; N]` syntax
//   - Look up: array literals, array indexing
//
// total cities:
//   - There is a method on arrays and slices to get the number of elements
//   - Look up: len method, slice methods
