#[cfg(test)]
mod setup;

const RING_NAMES: [&str; 4] = ["The One Ring", "Vilya", "Narya", "Nenya"];
const CHARACTERS: [&str; 4] = ["Gollum", "Bilbo", "Frodo", "Gandalf"];

fn take_ring_ownership(ring: String) -> String {
    // TODO: Take full ownership of the ring, modify it, and return the result
    ring
}

fn borrow_ring_safely(rings: &[String]) -> String {
    // TODO: Examine the ring collection via immutable borrow and return a description
    String::new()
}

fn corrupt_ring_power(ring: &mut String) -> bool {
    // TODO: Modify the ring through a mutable borrow and return true if corrupted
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// take_ring_ownership:
//   - Receiving a `String` by value means you own it; mutate then return
//   - Look up: move semantics, String::push_str
//
// borrow_ring_safely:
//   - A `&[String]` slice lets you read without owning; iterate to build output
//   - Look up: immutable references, slice iteration
//
// corrupt_ring_power:
//   - A `&mut String` lets you modify in place without taking ownership
//   - Look up: mutable references, String mutation methods
