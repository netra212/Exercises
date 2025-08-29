#[cfg(test)]
mod setup;

const RING_NAMES: [&str; 4] = ["The One Ring", "Vilya", "Narya", "Nenya"];
const CHARACTERS: [&str; 4] = ["Gollum", "Bilbo", "Frodo", "Gandalf"];

fn take_ring_ownership(ring: String) -> String {
    // TODO: Take complete ownership of a ring and modify it
    // Research: Understanding move semantics and ownership transfer in Rust
    ring
}

fn borrow_ring_safely(rings: &[String]) -> String {
    // TODO: Examine rings without taking ownership of the collection
    // Research: Immutable borrowing and slice iteration in Rust
    String::new()
}

fn corrupt_ring_power(ring: &mut String) -> bool {
    // TODO: Modify a ring's power level through mutable borrowing
    // Research: Mutable references and string modification methods in Rust
    false
}

fn main() {
    println!("=== The Lord of the Rings: Ownership Quest ===");

    // Test ring ownership transfer
    let one_ring = RING_NAMES[0].to_string();
    let modified_ring = take_ring_ownership(one_ring);
    println!("Ring after ownership transfer: {}", modified_ring);

    // Test ring borrowing
    let rings: Vec<String> = RING_NAMES.iter().map(|&s| s.to_string()).collect();
    let description = borrow_ring_safely(&rings);
    println!("Ring examination: {}", description);
    println!("Original rings still available: {:?}", rings);

    // Test ring corruption
    let mut corruptible_ring = String::from("Pure Ring of Power");
    let was_corrupted = corrupt_ring_power(&mut corruptible_ring);
    println!("Ring after corruption attempt: {} (corrupted: {})", corruptible_ring, was_corrupted);
}
