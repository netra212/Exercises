#[cfg(test)]
mod setup;

const _INITIAL_SCORES: [i32; 3] = [80, 90, 75];

fn add_elements(_data: Vec<i32>, _elements: &[i32]) -> Vec<i32> {
    // TODO: Append all elements from _elements to the end of _data and return it
    vec![]
}

fn remove_specific_item(_data: Vec<i32>, _value: i32) -> Vec<i32> {
    // TODO: Remove the first occurrence of _value from the vector and return it
    vec![]
}

fn update_at_index(_data: Vec<i32>, _index: usize, _new_value: i32) -> Vec<i32> {
    // TODO: Replace the element at _index with _new_value and return the vector
    vec![]
}

fn manage_vector_size(_data: Vec<i32>) -> (Vec<i32>, Option<i32>) {
    // TODO: Remove the last element and return (modified_vec, removed_element)
    (vec![], None)
}

fn main() {
    println!("=== Vector Mutations ===");

    // Test your implementations
    let mut scores = _INITIAL_SCORES.to_vec();
    println!("Original scores: {:?}", scores);

    // Add new scores
    scores = add_elements(scores, &[95, 87]);
    println!("After adding elements: {:?}", scores);

    // Remove a specific score
    scores = remove_specific_item(scores, 90);
    println!("After removing 90: {:?}", scores);

    // Update a score
    scores = update_at_index(scores, 1, 100);
    println!("After updating index 1: {:?}", scores);

    // Remove last element
    let (updated_scores, removed) = manage_vector_size(scores);
    println!("After removing last: {:?}, Removed: {:?}", updated_scores, removed);
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// add_elements:
//   - Look up: Vec::extend, Vec::push
//
// remove_specific_item:
//   - Find the index of the value first, then remove it
//   - Look up: Iterator::position, Vec::remove
//
// update_at_index:
//   - Direct index assignment on a mutable vector replaces the element
//   - Look up: indexing with [], mutable Vec
//
// manage_vector_size:
//   - Look up: Vec::pop — it removes and returns the last element as Option
