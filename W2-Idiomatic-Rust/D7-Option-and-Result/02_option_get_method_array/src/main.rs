#[cfg(test)]
mod setup;

const SPORTS: [&str; 5] = ["Soccer", "Basketball", "Tennis", "Swimming", "Running"];
const SCORES: [i32; 4] = [85, 92, 78, 95];
const NAMES: [&str; 6] = ["Alice", "Bob", "Charlie", "Diana", "Eve", "Frank"];

fn safe_get_sport(sports: &[&str], index: usize) -> Option<String> {
    // TODO: Safely get a sport at the given index and return it as an owned String
    // Research: Look up array methods for safe element access
    None
}

fn get_multiple_sports(sports: &[&str], indices: &[usize]) -> Vec<String> {
    // TODO: Get multiple sports by their indices, skip invalid indices
    // Research: Combine safe access with iteration and filtering
    vec![]
}

fn find_sport_position(sports: &[&str], target: &str) -> Option<usize> {
    // TODO: Find the index of a specific sport in the array
    // Research: Array methods for finding element positions
    None
}

fn get_score_range(scores: &[i32], start: usize, end: usize) -> Vec<i32> {
    // TODO: Safely get a range of scores from start to end (exclusive)
    // Research: Array slicing and safe access methods
    vec![]
}

fn main() {
    println!("=== Safe Array Access Practice ===");

    // Test your implementations
    println!("Sport at index 2: {:?}", safe_get_sport(&SPORTS, 2));
    println!("Sport at index 10: {:?}", safe_get_sport(&SPORTS, 10));

    let indices = [0, 2, 4, 10];
    println!("Multiple sports: {:?}", get_multiple_sports(&SPORTS, &indices));

    println!("Position of Tennis: {:?}", find_sport_position(&SPORTS, "Tennis"));
    println!("Position of Golf: {:?}", find_sport_position(&SPORTS, "Golf"));

    println!("Scores 1-3: {:?}", get_score_range(&SCORES, 1, 4));
    println!("Scores 2-10: {:?}", get_score_range(&SCORES, 2, 10));
}
