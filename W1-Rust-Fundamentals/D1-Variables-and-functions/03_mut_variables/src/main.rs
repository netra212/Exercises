#[cfg(test)]
mod setup;

fn main() {
    // TODO: Create a variable called 'plant_type' and assign it "Sunflower"
    let plant_type = "Unknown Plant";

    // TODO: Create a mutable variable called 'height_cm' and assign it the value 5
    let mut height_cm = 0;

    println!("{plant_type} is {height_cm}cm tall");

    // Plant grows with sunlight and water
    height_cm = height_cm + 1;
    println!("{plant_type} grew taller! Now {height_cm}cm tall");

    // TODO: Use a compound assignment operator to add 2cm to height_cm
    height_cm = height_cm + 2;
    println!("{plant_type} thrived in good conditions and reached {height_cm}cm");
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// main (mut variables):
//   - Variables are immutable by default; add a keyword to allow changes
//   - Look up: mut keyword, compound assignment operators (+=)
