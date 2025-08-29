#[cfg(test)]
mod setup;

use std::collections::HashMap;

const _FRUITS: [(&str, u32); 3] = [("apples", 50), ("bananas", 30), ("oranges", 25)];

fn create_inventory() -> HashMap<String, u32> {
    // TODO: Create and populate a HashMap with fruit inventory
    // Use the FRUITS constant to initialize the inventory
    // Research: HashMap creation and insertion methods
    HashMap::new()
}

fn update_stock(_inventory: HashMap<String, u32>, _item: &str, _new_quantity: u32) -> HashMap<String, u32> {
    // TODO: Update the quantity of an existing item in the inventory
    // Research: HashMap methods for updating values
    HashMap::new()
}

fn check_availability(_inventory: &HashMap<String, u32>, _item: &str) -> bool {
    // TODO: Check if an item exists in the inventory and has quantity > 0
    // Research: HashMap methods for checking key existence and accessing values
    false
}

fn add_new_item_safely(_inventory: HashMap<String, u32>, _item: &str, _quantity: u32) -> HashMap<String, u32> {
    // TODO: Add a new item only if it doesn't already exist
    // Don't overwrite existing items accidentally
    // Research: HashMap entry API and conditional insertion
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
