#[cfg(test)]
mod setup;

use std::collections::HashMap;

const PEOPLE: [(&str, u32); 3] = [("Alice", 25), ("Bob", 30), ("Carol", 28)];

fn access_user_age(_ages: &HashMap<String, u32>, _name: &str) -> Option<u32> {
    // TODO: Retrieve the age for _name without panicking; wrap the result in Option
    None
}

fn get_age_with_default(_ages: &HashMap<String, u32>, _name: &str, default: u32) -> u32 {
    // TODO: Return the age if found, or `default` if the key is missing
    default
}

fn check_multiple_users(_ages: &HashMap<String, u32>, _names: &[&str]) -> Vec<(String, Option<u32>)> {
    // TODO: For each name, pair it with its age Option and collect into a Vec
    vec![]
}

fn update_age_safely(_ages: HashMap<String, u32>, _name: &str, _new_age: u32) -> HashMap<String, u32> {
    // TODO: Update _name's age only if they already exist; never insert new users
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// access_user_age:
//   - HashMap::get returns an Option; copy the value out with map or deref
//   - Look up: HashMap::get, Option::copied
//
// get_age_with_default:
//   - Option has a method to unwrap or fall back to a default
//   - Look up: Option::unwrap_or, Option::copied
//
// check_multiple_users:
//   - Map over names, look each up, and collect the pairs
//   - Look up: Iterator::map, Iterator::collect
//
// update_age_safely:
//   - Check if the key exists before mutating; entry API can help
//   - Look up: HashMap::contains_key, HashMap::get_mut
