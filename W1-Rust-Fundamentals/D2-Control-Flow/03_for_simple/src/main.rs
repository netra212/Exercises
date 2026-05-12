#[cfg(test)]
mod setup;

fn main() {
    // TODO: Replace placeholders with correct color names: ["Red", "Green", "Blue", "Yellow"]
    let colors = ["PLACEHOLDER1", "PLACEHOLDER2", "PLACEHOLDER3", "PLACEHOLDER4"];

    // TODO: Fix the for loop to iterate through the colors array
    for wrong_var in [""] {
        println!("Color: {}", wrong_var);
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// for loop:
//   - Iterating over an array with `for` requires calling an iterator method on it
//   - Look up: for loops, iter method, array iteration
