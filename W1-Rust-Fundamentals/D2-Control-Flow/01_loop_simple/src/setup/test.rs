#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_animals_array_correct() {
    let source_code = get_source_code();
    let has_correct_animals = source_code.contains(r#"let animals = ["Cat", "Dog", "Bird"]"#);
    assert!(has_correct_animals, "Should have correct animals array assignment: let animals = [\"Cat\", \"Dog\", \"Bird\"] - replace the placeholders!");
}

#[test]
fn test_index_increment() {
    let source_code = get_source_code();
    let has_wrong_increment = source_code.contains("index += 0;");
    let has_correct_increment = source_code.contains("index += 1;") && !has_wrong_increment;
    assert!(has_correct_increment, "Should increment index by 1: 'index += 1;' - not 'index += 0;'!");
}

#[test]
fn test_break_condition() {
    let source_code = get_source_code();
    let has_correct_condition = source_code.contains("if index == animals.len()");
    assert!(has_correct_condition, "Should break when 'index == animals.len()' - not 'index == 0'!");
}

fn get_source_code() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../main.rs")
    }
}