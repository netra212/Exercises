#[cfg(test)]
mod setup;

fn main() {
    let area = calculate_area_explicit(6, 8);
    let perimeter = calculate_perimeter_idiomatic(12, 9);

    println!("Rectangle area (explicit): 6 × 8 = {}", area);
    println!("Rectangle perimeter (idiomatic): 2 × (12 + 9) = {}", perimeter);

    let result = display_welcome(); // result will be of type ()
    println!("Function returned: {:?}", result);
}

// TODO: Implement a function that calculates rectangle area using explicit return
// Look up function syntax, parameters, return types, and the 'return' keyword in Rust documentation
fn calculate_area_explicit(width: i32, height: i32) -> i32 {
    return 0; // TODO: Replace with correct calculation
}

// TODO: Implement a function that calculates rectangle perimeter using idiomatic Rust return
// Look up idiomatic return values (last expression without semicolon) in Rust documentation
fn calculate_perimeter_idiomatic(length: i32, width: i32) -> i32 {
    0 // TODO: Replace with correct calculation
}

// TODO: Implement a function that displays a welcome message and returns unit type ()
// Look up functions with no return value and the unit type in Rust documentation
fn display_welcome() {
    println!("PLACEHOLDER MESSAGE"); // TODO: Replace with correct message
}
