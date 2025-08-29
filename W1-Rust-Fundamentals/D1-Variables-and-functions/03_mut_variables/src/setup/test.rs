#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;


#[test]
fn test_plant_name() {
    let source_code = get_source_code();
    let has_sunflower = source_code.contains("let plant_type = \"Sunflower\"");
    assert!(has_sunflower, "Should assign: let plant_type = \"Sunflower\" - not \"Unknown Plant\"");
}

#[test]
fn test_initial_height() {
    let source_code = get_source_code();
    let has_height_5 = source_code.contains("let mut height_cm = 5");
    assert!(has_height_5, "Should declare: let mut height_cm = 5, not 0 or other placeholder");
}

#[test]
fn test_compound_assignment() {
    let source_code = get_source_code();
    let has_compound = source_code.contains("height_cm += 2");
    assert!(has_compound, "Should use compound assignment (+=)");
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