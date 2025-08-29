#[cfg(test)]
mod setup;

fn main() {
    println!("=== Understanding Vector Capacity ===\n");

    // Start with empty vector
    let mut numbers: Vec<i32> = Vec::new();
    println!("Empty vector:");
    println!("  Length: {}  Capacity: {}", numbers.len(), numbers.capacity());
    println!("  ^ No elements, no space allocated yet\n");

    // TODO 1: Push the first element (10) and see what happens
    // Replace 0 with 10
    numbers.push(0); // PLACEHOLDER
    println!("After adding first element:");
    println!("  Length: {}  Capacity: {}", numbers.len(), numbers.capacity());
    println!("  ^ Rust allocated space for 4 elements!\n");

    // TODO 2: Add more elements (20, 30, 40, 50)
    // Watch the capacity grow when we exceed it
    numbers.push(0); // PLACEHOLDER - replace with 20
    numbers.push(0); // PLACEHOLDER - replace with 30
    numbers.push(0); // PLACEHOLDER - replace with 40
    numbers.push(0); // PLACEHOLDER - replace with 50
    println!("After adding 5 total elements:");
    println!("  Length: {}  Capacity: {}", numbers.len(), numbers.capacity());
    println!("  ^ We exceeded 4, so Rust doubled the capacity to 8!\n");

    // TODO 3: Create a vector with pre-allocated space
    // Use Vec::with_capacity(10) instead of Vec::new()
    let reserved: Vec<i32> = Vec::new(); // PLACEHOLDER
    println!("Vector with pre-allocated capacity:");
    println!("  Length: {}  Capacity: {}", reserved.len(), reserved.capacity());
    println!("  ^ We reserved space for 10 elements upfront\n");

    println!("Key Idea:");
    println!("  Length    = how many elements you have");
    println!("  Capacity  = how much space is allocated");
    println!("  Vector grows automatically when needed!");
}
