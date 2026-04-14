#[cfg(test)]
mod setup;

fn main() {
    // TODO: Replace placeholders with correct animal names: ["Cat", "Dog", "Bird"]
    let animals = ["PLACEHOLDER1", "PLACEHOLDER2", "PLACEHOLDER3"];
    let mut index = 0;

    loop {
        println!("Animal: {}", animals[index]);

        // TODO: Increment the index to move to the next animal
        index += 0;

        // TODO: Break when all animals have been printed
        if index == 0 {
            break;
        }
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// loop body:
//   - `loop` runs forever until a `break` is hit; use the array length as the stop condition
//   - Look up: loop, break, len method, compound assignment operators
