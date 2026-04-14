#[cfg(test)]
mod setup;

const _COLORS: [&str; 3] = ["red", "blue", "green"];
const _SCORES: [i32; 5] = [85, 92, 78, 96, 88];

fn get_element_safely(_data: &[String], _index: usize) -> Option<String> {
    // TODO: Return the element at _index without risking a panic, wrapped in an Option
    None
}

fn get_with_bounds_check(_data: &[String], _index: usize) -> String {
    // TODO: Return the element or "Not found" if the index is out of bounds
    String::new()
}

fn slice_vector(_data: &[i32], _start: usize, _end: usize) -> Vec<i32> {
    // TODO: Return a copy of the elements between _start and _end indices
    vec![]
}

fn check_vector_properties(_data: &[i32]) -> (usize, bool, bool) {
    // TODO: Return (length, is_empty, contains_78)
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// get_element_safely:
//   - Slices have a method that returns Option instead of panicking on bad indices
//   - Look up: slice::get, Option
//
// get_with_bounds_check:
//   - Combine safe access with pattern matching to provide a default string
//   - Look up: Option::unwrap_or, if let
//
// slice_vector:
//   - Range indexing on a slice returns a sub-slice; convert it with to_vec
//   - Look up: slice ranges, to_vec
//
// check_vector_properties:
//   - Look up: len, is_empty, contains methods on slices
