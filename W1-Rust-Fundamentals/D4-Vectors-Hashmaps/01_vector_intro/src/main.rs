#[cfg(test)]
mod setup;

const _CONCEPTS: [&str; 3] = ["variables", "functions", "structs"];
const _LANGUAGES: [&str; 3] = ["Rust", "Python", "JavaScript"];

fn add_programming_concepts(_concepts_vec: Vec<String>) -> Vec<String> {
    // TODO: Push the three items from CONCEPTS into the vector and return it
    vec![]
}

fn create_languages_vector() -> Vec<String> {
    // TODO: Return a Vec already populated with the LANGUAGES strings
    vec![]
}

fn combine_vectors(_concepts: Vec<String>, _languages: Vec<String>) -> Vec<String> {
    // TODO: Merge both vectors into a single one and return it
    vec![]
}

fn main() {
    println!("=== Vector Introduction ===");

    // Test your implementations
    let concepts_vec = add_programming_concepts(Vec::new());
    println!("Programming concepts: {:?}", concepts_vec);

    let languages_vec = create_languages_vector();
    println!("Programming languages: {:?}", languages_vec);

    let combined = combine_vectors(concepts_vec, languages_vec);
    println!("Combined vector: {:?}", combined);
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// add_programming_concepts:
//   - Use push to add elements, or extend/append to add many at once
//   - Look up: Vec::push, Vec::extend, String conversion methods
//
// create_languages_vector:
//   - The vec! macro can initialize a vector with values in one step
//   - Look up: vec! macro, String::from, to_owned
//
// combine_vectors:
//   - One vector can absorb another's elements without allocating new space
//   - Look up: Vec::extend, Vec::append
