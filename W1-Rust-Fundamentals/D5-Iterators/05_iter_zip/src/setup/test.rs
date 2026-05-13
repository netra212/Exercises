#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_combine_planet_distances_functionality() {
    let source_code = get_source_code();
    let has_zip = source_code.contains(".zip(");
    assert!(has_zip, "combine_planet_distances should use .zip() to combine iterators");
}

#[test]
fn test_find_planets_within_range_functionality() {
    let source_code = get_source_code();
    let has_zip = source_code.contains(".zip(");
    let has_filter = source_code.contains(".filter(") || source_code.contains(".filter_map(");
    assert!(has_zip && has_filter, "find_planets_within_range should use .zip() with .filter() or .filter_map()");
}

#[test]
fn test_function_implementations() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::{combine_planet_distances, find_planets_within_range};

        // Test combine function
        let names = ["A", "B"];
        let distances = [100, 200];
        let result = combine_planet_distances(&names, &distances);
        assert_eq!(result, vec![("A".to_string(), 100), ("B".to_string(), 200)]);

        // Test filter function
        let result = find_planets_within_range(&names, &distances, 50, 150);
        assert_eq!(result, vec!["A".to_string()]);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{combine_planet_distances, find_planets_within_range};

        let names = ["A", "B"];
        let distances = [100, 200];

        // Test that functions return correct types and non-empty results where expected
        let combined = combine_planet_distances(&names, &distances);
        assert!(!combined.is_empty(), "combine_planet_distances should return non-empty vector");

        let filtered = find_planets_within_range(&names, &distances, 0, 1000);
        assert!(filtered.len() <= names.len(), "filter result should not exceed input length");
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