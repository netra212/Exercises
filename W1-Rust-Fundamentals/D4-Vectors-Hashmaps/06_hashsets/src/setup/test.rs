#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_find_common_elements_uses_intersection() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_intersection = source_code.contains(".intersection(") || source_code.contains("&") && source_code.contains("set");
        assert!(has_intersection, "find_common_elements should use set intersection operations");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement intersection
        let source_code = get_source_code();
        let has_intersection = source_code.contains(".intersection(");
        assert!(has_intersection, "find_common_elements should use .intersection() method");
    }
}

#[test]
fn test_get_unique_items_uses_symmetric_difference() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_sym_diff = source_code.contains(".symmetric_difference(") || source_code.contains(".difference(");
        assert!(has_sym_diff, "get_unique_items should use symmetric_difference or difference operations");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement symmetric_difference
        let source_code = get_source_code();
        let has_sym_diff = source_code.contains(".symmetric_difference(") || source_code.contains(".difference(");
        assert!(has_sym_diff, "get_unique_items should use symmetric_difference or difference operations");
    }
}

#[test]
fn test_check_membership_uses_contains() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_contains = source_code.contains(".contains(");
        assert!(has_contains, "check_membership should use .contains() method");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement .contains()
        let source_code = get_source_code();
        let has_contains = source_code.contains(".contains(");
        assert!(has_contains, "check_membership should use .contains() method");
    }
}

#[test]
fn test_merge_unique_collections_uses_union() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_union = source_code.contains(".union(") || source_code.contains(".extend(");
        assert!(has_union, "merge_unique_collections should use .union() or .extend() operations");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement .union() or .extend()
        let source_code = get_source_code();
        let has_union = source_code.contains(".union(") || source_code.contains(".extend(");
        assert!(has_union, "merge_unique_collections should use .union() or .extend() operations");
    }
}

#[test]
fn test_functions_work_correctly() {
    use std::collections::HashSet;

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::{find_common_elements, get_unique_items, check_membership, merge_unique_collections};

        let set_a: HashSet<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
        let set_b: HashSet<String> = ["b", "c", "d"].iter().map(|s| s.to_string()).collect();

        // Test intersection
        let common = find_common_elements(&set_a, &set_b);
        assert!(common.contains("b") && common.contains("c"));
        assert_eq!(common.len(), 2);

        // Test symmetric difference
        let unique = get_unique_items(&set_a, &set_b);
        assert!(unique.contains("a") && unique.contains("d"));
        assert_eq!(unique.len(), 2);

        // Test membership
        let membership = check_membership(&set_a, &["a", "x"]);
        assert_eq!(membership.len(), 2);
        assert_eq!(membership[0], ("a".to_string(), true));
        assert_eq!(membership[1], ("x".to_string(), false));

        // Test merge
        let merged = merge_unique_collections(vec![set_a, set_b]);
        assert_eq!(merged.len(), 4); // a, b, c, d
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{find_common_elements, get_unique_items, check_membership, merge_unique_collections};

        let set_a: HashSet<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
        let set_b: HashSet<String> = ["b", "c", "d"].iter().map(|s| s.to_string()).collect();

        // Test intersection
        let common = find_common_elements(&set_a, &set_b);
        assert!(common.contains("b") && common.contains("c"), "find_common_elements should return elements present in both sets");
        assert_eq!(common.len(), 2, "find_common_elements should return exactly 2 common elements");

        // Test symmetric difference
        let unique = get_unique_items(&set_a, &set_b);
        assert!(unique.contains("a") && unique.contains("d"), "get_unique_items should return elements unique to each set");
        assert_eq!(unique.len(), 2, "get_unique_items should return exactly 2 unique elements");

        // Test membership
        let membership = check_membership(&set_a, &["a", "x"]);
        assert_eq!(membership.len(), 2, "check_membership should return results for all checked items");
        assert_eq!(membership[0], ("a".to_string(), true), "check_membership should return true for existing element");
        assert_eq!(membership[1], ("x".to_string(), false), "check_membership should return false for non-existing element");

        // Test merge
        let merged = merge_unique_collections(vec![set_a, set_b]);
        assert_eq!(merged.len(), 4, "merge_unique_collections should return all unique elements from both sets");
        assert!(merged.contains("a") && merged.contains("b") && merged.contains("c") && merged.contains("d"), "merge_unique_collections should contain all elements: a, b, c, d");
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