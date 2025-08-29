#[cfg(test)]
mod setup;

fn main() {
    // TODO: Replace placeholders with correct fruit names: ["Apple", "Banana", "Orange"]
    let fruits = ["PLACEHOLDER1", "PLACEHOLDER2", "PLACEHOLDER3"];
    let mut index = 0;

    // TODO: Fix the while condition to properly iterate through all fruits
    // Look up how to get the length of an array in Rust documentation
    while index < 0 {
        println!("Fruit: {}", fruits[index]);

        // TODO: Increment the index to move to the next fruit
        // Look up compound assignment operators in Rust documentation
        index += 0;
    }

    println!("Done!");
}
