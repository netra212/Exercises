#[cfg(test)]
mod setup;

const CHARACTERS: [&str; 4] = ["Mario", "Luigi", "Peach", "Bowser"];

fn create_character_backup(name: &str) -> (String, String) {
    // TODO: Return both an original and an independent copy of the character name
    (String::new(), String::new())
}

fn demonstrate_copy_semantics(lives: i32) -> (i32, i32) {
    // TODO: Return two separate copies of the lives count
    (0, 0)
}

fn handle_ownership_transfer(character: String) -> String {
    // TODO: Clone the character so you keep a copy, then return the clone
    character
}

fn compare_memory_addresses(data: &str) -> (String, String, bool) {
    // TODO: Create two independent Strings from data and check if they point to the same memory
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// create_character_backup:
//   - Heap-allocated types like String must be explicitly duplicated
//   - Look up: clone method, Clone trait
//
// demonstrate_copy_semantics:
//   - Primitive types like i32 are copied automatically when assigned or passed
//   - Look up: Copy trait, stack allocation
//
// compare_memory_addresses:
//   - Two independently cloned Strings live at different heap addresses
//   - Look up: as_ptr, pointer comparison
