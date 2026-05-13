#[cfg(test)]
mod setup;

use std::collections::HashMap;

const _FRUITS: [(&str, u32); 3] = [("apples", 50), ("bananas", 30), ("oranges", 25)];

fn create_inventory() -> HashMap<String, u32> {
    // TODO: Build and return a HashMap populated from the FRUITS constant
    HashMap::new()
}

fn update_stock(_inventory: HashMap<String, u32>, _item: &str, _new_quantity: u32) -> HashMap<String, u32> {
    // TODO: Update the quantity of _item and return the modified map
    HashMap::new()
}

fn check_availability(_inventory: &HashMap<String, u32>, _item: &str) -> bool {
    // TODO: Return true if _item exists and its quantity is greater than zero
    false
}

fn add_new_item_safely(_inventory: HashMap<String, u32>, _item: &str, _quantity: u32) -> HashMap<String, u32> {
    // TODO: Insert _item only if it is not already in the map, then return it
    HashMap::new()
}

fn main() {
    println!("=== HashMap Basics ===");

    // Test your implementations
    let mut inventory = create_inventory();
    println!("Initial inventory: {:#?}", inventory);

    // Update stock
    inventory = update_stock(inventory, "oranges", 40);
    println!("After updating oranges: {:#?}", inventory);

    // Check availability
    let has_apples = check_availability(&inventory, "apples");
    let has_grapes = check_availability(&inventory, "grapes");
    println!("Has apples: {}, Has grapes: {}", has_apples, has_grapes);

    // Add new item safely
    inventory = add_new_item_safely(inventory, "grapes", 15);
    println!("After adding grapes: {:#?}", inventory);

    // Try to add existing item safely (should not overwrite)
    inventory = add_new_item_safely(inventory, "apples", 999);
    println!("After trying to add apples again: {:#?}", inventory);
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// create_inventory:
//   - Loop over the constant and insert each pair; convert &str keys to String
//   - Look up: HashMap::insert, for loops
//
// update_stock:
//   - Indexing a HashMap by key gives a mutable reference to the value
//   - Look up: HashMap::get_mut, direct index assignment
//
// check_availability:
//   - Look up: HashMap::get, Option pattern matching
//
// add_new_item_safely:
//   - The entry API lets you insert only when the key is absent
//   - Look up: HashMap::entry, Entry::or_insert
