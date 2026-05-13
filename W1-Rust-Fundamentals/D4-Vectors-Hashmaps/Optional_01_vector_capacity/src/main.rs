#[cfg(test)]
mod setup;

fn main() {
    println!("=== Understanding Vector Capacity ===\n");

    // Start with empty vector
    let mut numbers: Vec<i32> = Vec::new();
    println!("Empty vector:");
    println!("  Length: {}  Capacity: {}", numbers.len(), numbers.capacity());
    println!("  ^ No elements, no space allocated yet\n");

    // TODO: Push 10 as the first element
    numbers.push(0); // PLACEHOLDER
    println!("After adding first element:");
    println!("  Length: {}  Capacity: {}", numbers.len(), numbers.capacity());
    println!("  ^ Rust allocated space for 4 elements!\n");

    // TODO: Push 20, 30, 40, and 50 to exceed the initial capacity
    numbers.push(0); // PLACEHOLDER - replace with 20
    numbers.push(0); // PLACEHOLDER - replace with 30
    numbers.push(0); // PLACEHOLDER - replace with 40
    numbers.push(0); // PLACEHOLDER - replace with 50
    println!("After adding 5 total elements:");
    println!("  Length: {}  Capacity: {}", numbers.len(), numbers.capacity());
    println!("  ^ We exceeded 4, so Rust doubled the capacity to 8!\n");

    // TODO: Create a vector pre-allocated for 10 elements instead of Vec::new()
    let reserved: Vec<i32> = Vec::new(); // PLACEHOLDER
    println!("Vector with pre-allocated capacity:");
    println!("  Length: {}  Capacity: {}", reserved.len(), reserved.capacity());
    println!("  ^ We reserved space for 10 elements upfront\n");

    println!("Key Idea:");
    println!("  Length    = how many elements you have");
    println!("  Capacity  = how much space is allocated");
    println!("  Vector grows automatically when needed!");
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// push placeholder values:
//   - Replace the 0 argument with the actual number shown in the comment
//   - Look up: Vec::push
//
// reserved vector:
//   - There is a Vec constructor that accepts an initial capacity argument
//   - Look up: Vec::with_capacity
