#[cfg(test)]
mod setup;

const _COLORS: [&str; 3] = ["red", "blue", "green"];
const _SCORES: [i32; 5] = [85, 92, 78, 96, 88];

fn get_element_safely(_data: &[String], _index: usize) -> Option<String> {
    // TODO: Access an element at the given index without risking a panic
    // Research: Safe methods for accessing vector elements
    None
}

fn get_with_bounds_check(_data: &[String], _index: usize) -> String {
    // TODO: Get element or return "Not found" if index is out of bounds
    // Research: Pattern matching with Option types
    String::new()
}

fn slice_vector(_data: &[i32], _start: usize, _end: usize) -> Vec<i32> {
    // TODO: Extract a portion of the vector between start and end indices
    // Research: Vector slicing methods
    vec![]
}

fn check_vector_properties(_data: &[i32]) -> (usize, bool, bool) {
    // TODO: Return (length, is_empty, contains_specific_value)
    // Check if the vector contains the value 78
    // Research: Vector utility methods for length, emptiness, and searching
    (0, false, false)
}

fn main() {
    println!("=== Vector Element Access ===");

    // Test your implementations
    let colors_vec: Vec<String> = _COLORS.iter().map(|s| s.to_string()).collect();

    if let Some(color) = get_element_safely(&colors_vec, 1) {
        println!("Second color (safe access): {}", color);
    }

    println!("Element at index 5: {}", get_with_bounds_check(&colors_vec, 5));
    println!("Element at index 2: {}", get_with_bounds_check(&colors_vec, 2));

    let scores_vec: Vec<i32> = _SCORES.to_vec();
    let slice = slice_vector(&scores_vec, 1, 4);
    println!("Sliced scores (1-4): {:?}", slice);

    let (length, is_empty, contains_78) = check_vector_properties(&scores_vec);
    println!("Vector properties - Length: {}, Empty: {}, Contains 78: {}", length, is_empty, contains_78);
}
