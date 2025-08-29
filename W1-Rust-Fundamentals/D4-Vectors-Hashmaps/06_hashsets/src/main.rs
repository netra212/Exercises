#[cfg(test)]
mod setup;

use std::collections::HashSet;

const TAGS_GROUP_A: [&str; 3] = ["beginner", "tutorial", "rust"];
const TAGS_GROUP_B: [&str; 3] = ["advanced", "tutorial", "python"];

fn find_common_elements(_set_a: &HashSet<String>, _set_b: &HashSet<String>) -> HashSet<String> {
    // TODO: Find elements that exist in both sets
    // Research: Set operations for finding intersections
    HashSet::new()
}

fn get_unique_items(_set_a: &HashSet<String>, _set_b: &HashSet<String>) -> HashSet<String> {
    // TODO: Get elements that exist in only one set (symmetric difference)
    // Research: Set operations for finding differences
    HashSet::new()
}

fn check_membership(_tags: &HashSet<String>, _items_to_check: &[&str]) -> Vec<(String, bool)> {
    // TODO: Check which items from the list exist in the set
    // Return pairs of (item, exists_in_set)
    // Research: HashSet methods for checking membership
    vec![]
}

fn merge_unique_collections(_sets: Vec<HashSet<String>>) -> HashSet<String> {
    // TODO: Combine multiple sets into one, maintaining uniqueness
    // Research: HashSet methods for combining collections
    HashSet::new()
}

fn main() {
    println!("=== HashSet Operations ===");

    // Create test sets
    let set_a: HashSet<String> = TAGS_GROUP_A.iter().map(|s| s.to_string()).collect();
    let set_b: HashSet<String> = TAGS_GROUP_B.iter().map(|s| s.to_string()).collect();

    println!("Set A: {:?}", set_a);
    println!("Set B: {:?}", set_b);

    // Test your implementations
    let common = find_common_elements(&set_a, &set_b);
    println!("Common elements: {:?}", common);

    let unique = get_unique_items(&set_a, &set_b);
    println!("Unique to each set: {:?}", unique);

    let membership = check_membership(&set_a, &["beginner", "advanced", "tutorial"]);
    println!("Membership check: {:?}", membership);

    let merged = merge_unique_collections(vec![set_a, set_b]);
    println!("Merged sets: {:?}", merged);
}
