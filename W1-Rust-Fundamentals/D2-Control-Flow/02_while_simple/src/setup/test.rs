#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_fruits_array_correct() {
    let source_code = get_source_code();
    let has_correct_fruits = source_code.contains(r#"let fruits = ["Apple", "Banana", "Orange"]"#);
    assert!(has_correct_fruits, "Should have correct fruits array assignment: let fruits = [\"Apple\", \"Banana\", \"Orange\"] - replace the placeholders!");
}

#[test]
fn test_while_condition() {
    let source_code = get_source_code();
    let has_correct_condition = source_code.contains("while index < fruits.len()");
    assert!(has_correct_condition, "Should use correct while condition: 'while index < fruits.len()' - not 'while index < 0'!");
}

#[test]
fn test_index_increment() {
    let source_code = get_source_code();
    let has_wrong_increment = source_code.contains("index += 0;");
    let has_correct_increment = source_code.contains("index += 1;") && !has_wrong_increment;
    assert!(has_correct_increment, "Should increment index by 1: 'index += 1;' - not 'index += 0;'!");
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