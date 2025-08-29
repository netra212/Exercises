#[cfg(test)]
mod setup;

use std::collections::HashMap;

const PEOPLE: [(&str, u32); 3] = [("Alice", 25), ("Bob", 30), ("Carol", 28)];

fn access_user_age(_ages: &HashMap<String, u32>, _name: &str) -> Option<u32> {
    // TODO: Safely retrieve a user's age without panicking
    // Research: HashMap methods for safe value access
    None
}

fn get_age_with_default(_ages: &HashMap<String, u32>, _name: &str, default: u32) -> u32 {
    // TODO: Get a user's age or return a default value if not found
    // Research: Option methods for providing fallback values
    default
}

fn check_multiple_users(_ages: &HashMap<String, u32>, _names: &[&str]) -> Vec<(String, Option<u32>)> {
    // TODO: Check ages for multiple users and return results
    // Format: (name, age_option) for each user
    // Research: Iterating and mapping over collections
    vec![]
}

fn update_age_safely(_ages: HashMap<String, u32>, _name: &str, _new_age: u32) -> HashMap<String, u32> {
    // TODO: Update a user's age only if they already exist in the map
    // Don't add new users, only update existing ones
    // Research: HashMap methods for conditional updates
    HashMap::new()
}

fn main() {
    println!("=== HashMap Access Patterns ===");

    // Create and populate ages HashMap
    let mut ages: HashMap<String, u32> = HashMap::new();
    for (name, age) in PEOPLE {
        ages.insert(name.to_string(), age);
    }

    // Test your implementations
    println!("Ages: {:?}", ages);

    // Safe access
    if let Some(age) = access_user_age(&ages, "Alice") {
        println!("Alice's age (safe): {}", age);
    }

    // Access with default
    let bob_age = get_age_with_default(&ages, "Bob", 0);
    let dave_age = get_age_with_default(&ages, "Dave", 0);
    println!("Bob's age: {}, Dave's age: {}", bob_age, dave_age);

    // Multiple users
    let results = check_multiple_users(&ages, &["Alice", "Dave", "Carol"]);
    println!("Multiple users: {:?}", results);

    // Safe update
    let updated_ages = update_age_safely(ages, "Alice", 26);
    println!("After update: {:?}", updated_ages);
}
