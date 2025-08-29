#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_sum_all_distances_functionality() {
    let source_code = get_source_code();
    let has_fold = source_code.contains(".fold(");
    assert!(has_fold, "sum_all_distances should use .fold() method for accumulation");
}

#[test]
fn test_count_planets_beyond_distance_functionality() {
    let source_code = get_source_code();
    let has_fold = source_code.contains(".fold(");
    let has_condition = source_code.contains("if") || source_code.contains(">");
    assert!(has_fold && has_condition, "count_planets_beyond_distance should use .fold() with conditional logic");
}

#[test]
fn test_function_implementations() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::{sum_all_distances, count_planets_beyond_distance};

        // Test distance sum
        let distances = [100, 200, 300];
        let result = sum_all_distances(&distances);
        assert_eq!(result, 600);

        // Test count beyond threshold
        let result = count_planets_beyond_distance(&distances, 150);
        assert_eq!(result, 2); // 200 and 300 are > 150
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{sum_all_distances, count_planets_beyond_distance};

        let distances = [100, 200, 300];

        // Test that functions return expected types and reasonable values
        let sum = sum_all_distances(&distances);
        assert!(sum > 0, "sum_all_distances should return positive sum");

        let count = count_planets_beyond_distance(&distances, 150);
        assert!(count <= distances.len(), "count should not exceed array length");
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