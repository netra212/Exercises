#[cfg(test)]
mod setup;

const _CONCEPTS: [&str; 3] = ["variables", "functions", "structs"];
const _LANGUAGES: [&str; 3] = ["Rust", "Python", "JavaScript"];

fn add_programming_concepts(_concepts_vec: Vec<String>) -> Vec<String> {
    // TODO: Add three programming concepts to the vector
    // Use the CONCEPTS constant and try different string conversion methods
    // Research: String conversion methods (.into(), String::from(), .to_owned())
    vec![]
}

fn create_languages_vector() -> Vec<String> {
    // TODO: Create a vector with initial values containing programming languages
    // Use the LANGUAGES constant and convert each to String
    // Research: Vector initialization with values (vec! macro)
    vec![]
}

fn combine_vectors(_concepts: Vec<String>, _languages: Vec<String>) -> Vec<String> {
    // TODO: Combine two vectors into one collection
    // Research: Vector methods for combining collections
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
