#[cfg(test)]
mod setup;

fn main() {
    // TODO: Create a variable called 'plant_type' and assign it "Sunflower"
    // Look up string literals and variable binding in Rust documentation
    let plant_type = "Unknown Plant";

    // TODO: Create a mutable variable called 'height_cm' and assign it the value 5
    // Look up the 'mut' keyword and mutable variables in Rust documentation
    let mut height_cm = 0;

    println!("{plant_type} is {height_cm}cm tall");

    // Plant grows with sunlight and water
    height_cm = height_cm + 1;
    println!("{plant_type} grew taller! Now {height_cm}cm tall");

    // TODO: Use compound assignment operator to add 2cm to height_cm
    // Look up compound assignment operators (like +=) in Rust documentation
    height_cm = height_cm + 2;
    println!("{plant_type} thrived in good conditions and reached {height_cm}cm");
}
