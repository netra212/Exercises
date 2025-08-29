#[cfg(test)]
mod setup;

fn main() {
    // TODO: Replace placeholders with correct animal names: ["Cat", "Dog", "Bird"]
    let animals = ["PLACEHOLDER1", "PLACEHOLDER2", "PLACEHOLDER3"];
    let mut index = 0;

    loop {
        println!("Animal: {}", animals[index]);

        // TODO: Increment the index to move to the next animal
        // Look up compound assignment operators in Rust documentation
        index += 0;

        // TODO: Add break condition when we've printed all animals
        // Look up how to get the length of an array in Rust documentation
        if index == 0 {
            break;
        }
    }
}
