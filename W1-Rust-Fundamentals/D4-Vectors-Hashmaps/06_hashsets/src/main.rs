#[cfg(test)]
mod setup;

use std::collections::HashSet;

const TAGS_GROUP_A: [&str; 3] = ["beginner", "tutorial", "rust"];
const TAGS_GROUP_B: [&str; 3] = ["advanced", "tutorial", "python"];

fn find_common_elements(_set_a: &HashSet<String>, _set_b: &HashSet<String>) -> HashSet<String> {
    // TODO: Return elements that appear in both sets
    HashSet::new()
}

fn get_unique_items(_set_a: &HashSet<String>, _set_b: &HashSet<String>) -> HashSet<String> {
    // TODO: Return elements that appear in exactly one of the two sets (symmetric difference)
    HashSet::new()
}

fn check_membership(_tags: &HashSet<String>, _items_to_check: &[&str]) -> Vec<(String, bool)> {
    // TODO: For each item, return a pair of (item, exists_in_set)
    vec![]
}

fn merge_unique_collections(_sets: Vec<HashSet<String>>) -> HashSet<String> {
    // TODO: Combine all sets into one, keeping only unique elements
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// find_common_elements:
//   - HashSet has a built-in set operation for finding shared elements
//   - Look up: HashSet::intersection, Iterator::collect
//
// get_unique_items:
//   - HashSet has a built-in set operation for elements in one set but not both
//   - Look up: HashSet::symmetric_difference
//
// check_membership:
//   - Look up: HashSet::contains, Iterator::map
//
// merge_unique_collections:
//   - Extend a HashSet with another to merge without duplicates
//   - Look up: HashSet::extend, for loops over Vec
