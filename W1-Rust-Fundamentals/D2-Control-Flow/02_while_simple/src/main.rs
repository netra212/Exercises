#[cfg(test)]
mod setup;

fn main() {
    // TODO: Replace placeholders with correct fruit names: ["Apple", "Banana", "Orange"]
    let fruits = ["PLACEHOLDER1", "PLACEHOLDER2", "PLACEHOLDER3"];
    let mut index = 0;

    // TODO: Fix the while condition to iterate through all fruits
    while index < 0 {
        println!("Fruit: {}", fruits[index]);

        // TODO: Increment the index to move to the next fruit
        index += 0;
    }

    println!("Done!");
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// while loop:
//   - The condition should compare `index` against the number of elements in the array
//   - Look up: while loop, len method, compound assignment operators
