#[cfg(test)]
mod setup;

fn main() {
    // TODO: Set correct boolean values for the weather scenario
    // Look up boolean types and values in Rust documentation
    let is_sunny = false;
    let has_umbrella = true;

    // TODO: Fix the logical condition to check for sunny weather AND no umbrella
    // Look up logical operators (&&, ||, !) in Rust documentation
    if is_sunny || has_umbrella {
        println!("Perfect weather for a picnic!");
    }


    // TODO: Set correct boolean values for the weekend scenario
    // Look up boolean types and values in Rust documentation
    let is_weekend = false;
    let has_homework = true;

    // TODO: Fix the logical condition to check for weekend OR no homework
    // Look up logical operators (&&, ||, !) in Rust documentation
    if is_weekend && has_homework {
        println!("Time to relax and have fun!");
    }
}
