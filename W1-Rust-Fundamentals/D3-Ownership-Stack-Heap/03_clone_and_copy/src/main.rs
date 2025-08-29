#[cfg(test)]
mod setup;

const CHARACTERS: [&str; 4] = ["Mario", "Luigi", "Peach", "Bowser"];

fn create_character_backup(name: &str) -> (String, String) {
    // TODO: Create both an original and backup copy of character data
    // Research: Look up methods for duplicating heap-allocated strings in Rust
    (String::new(), String::new())
}

fn demonstrate_copy_semantics(lives: i32) -> (i32, i32) {
    // TODO: Show how primitive types behave differently from heap data
    // Research: Which Rust types implement Copy trait automatically
    (0, 0)
}

fn handle_ownership_transfer(character: String) -> String {
    // TODO: Transfer ownership while keeping original accessible through cloning
    // Research: How to prevent move semantics when you need to keep using data
    character
}

fn compare_memory_addresses(data: &str) -> (String, String, bool) {
    // TODO: Create two versions and check if they share memory locations
    // Research: Methods to inspect memory addresses and compare heap allocations
    (String::new(), String::new(), false)
}

fn main() {
    println!("=== Clone vs Copy Demonstration ===");

    // Test your implementations
    let (original, backup) = create_character_backup("Mario");
    println!("Original: {}, Backup: {}", original, backup);

    let (lives1, lives2) = demonstrate_copy_semantics(3);
    println!("Lives 1: {}, Lives 2: {}", lives1, lives2);

    let character_name = String::from("Luigi");
    let processed = handle_ownership_transfer(character_name);
    println!("Processed character: {}", processed);

    let (str1, str2, same_memory) = compare_memory_addresses("Peach");
    println!("String 1: {}, String 2: {}, Same memory: {}", str1, str2, same_memory);
}
