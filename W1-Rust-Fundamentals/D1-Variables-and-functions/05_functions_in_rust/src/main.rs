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

// TODO: Implement using explicit `return` keyword
fn calculate_area_explicit(width: i32, height: i32) -> i32 {
    return 0; // TODO: Replace with correct calculation
}

// TODO: Implement using idiomatic implicit return (last expression, no semicolon)
fn calculate_perimeter_idiomatic(length: i32, width: i32) -> i32 {
    0 // TODO: Replace with correct calculation
}

// TODO: Implement to print a welcome message; return type is unit ()
fn display_welcome() {
    println!("PLACEHOLDER MESSAGE"); // TODO: Replace with correct message
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// calculate_area_explicit:
//   - Use the `return` keyword with the product of the two parameters
//   - Look up: return keyword, fn syntax
//
// calculate_perimeter_idiomatic:
//   - The last expression without a semicolon is the implicit return value
//   - Look up: implicit return, expression vs statement
//
// display_welcome:
//   - Functions with no `->` annotation return the unit type `()`
//   - Look up: unit type, println! macro
