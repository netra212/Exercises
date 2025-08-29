#[cfg(test)]
mod setup;

fn main() {
    // TODO: Create an array called 'cities' with these 3 cities: "Tokyo", "London", "Sydney"
    // Look up array syntax and initialization in Rust documentation
    let cities = ["PLACEHOLDER1", "PLACEHOLDER2", "PLACEHOLDER3"];

    // Print each city using indexing
    println!("First city: {}", cities[0]);
    println!("Second city: {}", cities[1]);
    println!("Third city: {}", cities[2]);

    // TODO: Print the total number of cities using the appropriate array method
    // Look up array methods for getting length/size in Rust documentation
    println!("Total cities: {}", cities.len());
}
