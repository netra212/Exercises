#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_transform_to_uppercase_functionality() {
    let source_code = get_source_code();
    let has_map = source_code.contains(".map(");
    let has_to_uppercase = source_code.contains(".to_uppercase()");
    assert!(has_map && has_to_uppercase, "transform_to_uppercase should use .map() with .to_uppercase()");
}

#[test]
fn test_add_prefix_to_names_functionality() {
    let source_code = get_source_code();
    let has_map = source_code.contains(".map(");
    let has_format = source_code.contains("format!");
    assert!(has_map && has_format, "add_prefix_to_names should use .map() with format! macro");
}

#[test]
fn test_convert_distances_to_au_functionality() {
    let source_code = get_source_code();
    let has_map = source_code.contains(".map(");
    let has_division = source_code.contains("/ 150.0");
    assert!(has_map && has_division, "convert_distances_to_au should use .map() and divide by 150.0");
}

#[test]
fn test_create_planet_info_functionality() {
    let source_code = get_source_code();
    let has_zip = source_code.contains(".zip(");
    let has_map = source_code.contains(".map(");
    assert!(has_zip && has_map, "create_planet_info should use .zip() and .map() to combine arrays");
}

#[test]
fn test_function_implementations() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::{transform_to_uppercase, add_prefix_to_names, convert_distances_to_au, create_planet_info};

        // Test uppercase transformation
        let names = ["earth", "mars"];
        let result = transform_to_uppercase(&names);
        assert_eq!(result, vec!["EARTH".to_string(), "MARS".to_string()]);

        // Test prefix addition
        let result = add_prefix_to_names(&names, "Planet");
        assert_eq!(result, vec!["Planet earth".to_string(), "Planet mars".to_string()]);

        // Test distance conversion
        let distances = [150, 300];
        let result = convert_distances_to_au(&distances);
        assert_eq!(result, vec![1.0, 2.0]);

        // Test info creation
        let result = create_planet_info(&names, &distances);
        assert_eq!(result, vec![
            "earth is 150 million km from the sun".to_string(),
            "mars is 300 million km from the sun".to_string()
        ]);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{transform_to_uppercase, add_prefix_to_names, convert_distances_to_au, create_planet_info};

        let names = ["earth", "mars"];
        let distances = [150, 300];

        // Test that functions return correct types and non-empty results
        let uppercase = transform_to_uppercase(&names);
        assert!(!uppercase.is_empty(), "transform_to_uppercase should return non-empty vector");

        let prefixed = add_prefix_to_names(&names, "Planet");
        assert!(!prefixed.is_empty(), "add_prefix_to_names should return non-empty vector");

        let au_distances = convert_distances_to_au(&distances);
        assert!(!au_distances.is_empty(), "convert_distances_to_au should return non-empty vector");

        let info = create_planet_info(&names, &distances);
        assert!(!info.is_empty(), "create_planet_info should return non-empty vector");
    }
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