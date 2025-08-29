#[cfg(test)]
mod setup;

const _INITIAL_SCORES: [i32; 3] = [80, 90, 75];

fn add_elements(_data: Vec<i32>, _elements: &[i32]) -> Vec<i32> {
    // TODO: Add multiple elements to the end of the vector
    // Research: Vector methods for adding elements
    vec![]
}

fn remove_specific_item(_data: Vec<i32>, _value: i32) -> Vec<i32> {
    // TODO: Remove the first occurrence of a specific value from the vector
    // Research: Vector methods for finding and removing specific elements
    vec![]
}

fn update_at_index(_data: Vec<i32>, _index: usize, _new_value: i32) -> Vec<i32> {
    // TODO: Update the element at the given index with a new value
    // Research: Safe ways to modify vector elements at specific positions
    vec![]
}

fn manage_vector_size(_data: Vec<i32>) -> (Vec<i32>, Option<i32>) {
    // TODO: Remove and return the last element from the vector
    // Return the modified vector and the removed element (if any)
    // Research: Vector methods for removing elements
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
