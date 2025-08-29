#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_access_user_age_uses_get() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_get = source_code.contains(".get(");
        assert!(has_get, "access_user_age should use .get() method for safe access");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement .get()
        let source_code = get_source_code();
        let has_get = source_code.contains(".get(");
        assert!(has_get, "access_user_age should use .get() method for safe access");
    }
}

#[test]
fn test_get_age_with_default_uses_unwrap_or() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_unwrap_or = source_code.contains(".unwrap_or(") || source_code.contains("unwrap_or_default()");
        assert!(has_unwrap_or, "get_age_with_default should use .unwrap_or() or similar for default values");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement .unwrap_or()
        let source_code = get_source_code();
        let has_unwrap_or = source_code.contains(".unwrap_or(") || source_code.contains("unwrap_or_default()");
        assert!(has_unwrap_or, "get_age_with_default should use .unwrap_or() or similar for default values");
    }
}

#[test]
fn test_check_multiple_users_uses_iteration() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_iter = source_code.contains(".iter()") || source_code.contains("for ") || source_code.contains(".map(");
        assert!(has_iter, "check_multiple_users should use iteration (.iter(), for loop, or .map())");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement iteration
        let source_code = get_source_code();
        let has_iter = source_code.contains(".iter().") || source_code.contains("for name in") || source_code.contains(".map(|");
        assert!(has_iter, "check_multiple_users should use iteration (.iter(), for loop, or .map())");
    }
}

#[test]
fn test_update_age_safely_checks_existence() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_check = source_code.contains(".contains_key(") || source_code.contains("if let") || source_code.contains(".get(");
        assert!(has_check, "update_age_safely should check if key exists before updating");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement existence checking
        let source_code = get_source_code();
        let has_check = source_code.contains(".contains_key(") || source_code.contains("if let Some") || (source_code.contains(".get(") && source_code.contains("is_some"));
        assert!(has_check, "update_age_safely should check if key exists before updating");
    }
}

#[test]
fn test_functions_work_correctly() {
    use std::collections::HashMap;

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::{access_user_age, get_age_with_default, check_multiple_users, update_age_safely};

        let mut ages = HashMap::new();
        ages.insert("Alice".to_string(), 25);
        ages.insert("Bob".to_string(), 30);

        // Test access_user_age
        assert_eq!(access_user_age(&ages, "Alice"), Some(25));
        assert_eq!(access_user_age(&ages, "Dave"), None);

        // Test get_age_with_default
        assert_eq!(get_age_with_default(&ages, "Alice", 0), 25);
        assert_eq!(get_age_with_default(&ages, "Dave", 0), 0);

        // Test check_multiple_users
        let results = check_multiple_users(&ages, &["Alice", "Dave"]);
        assert_eq!(results.len(), 2);
        assert_eq!(results[0], ("Alice".to_string(), Some(25)));
        assert_eq!(results[1], ("Dave".to_string(), None));

        // Test update_age_safely
        let updated = update_age_safely(ages.clone(), "Alice", 26);
        assert_eq!(updated.get("Alice"), Some(&26));

        let no_update = update_age_safely(ages, "Dave", 35);
        assert_eq!(no_update.get("Dave"), None); // Should not add new user
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{access_user_age, get_age_with_default, check_multiple_users, update_age_safely};

        let mut ages = HashMap::new();
        ages.insert("Alice".to_string(), 25);
        ages.insert("Bob".to_string(), 30);

        // Test access_user_age
        assert_eq!(access_user_age(&ages, "Alice"), Some(25), "access_user_age should return Some(25) for existing user Alice");
        assert_eq!(access_user_age(&ages, "Dave"), None, "access_user_age should return None for non-existing user Dave");

        // Test get_age_with_default
        assert_eq!(get_age_with_default(&ages, "Alice", 0), 25, "get_age_with_default should return actual age for existing user");
        assert_eq!(get_age_with_default(&ages, "Dave", 0), 0, "get_age_with_default should return default value for non-existing user");

        // Test check_multiple_users
        let results = check_multiple_users(&ages, &["Alice", "Dave"]);
        assert_eq!(results.len(), 2, "check_multiple_users should return results for all requested users");
        assert_eq!(results[0], ("Alice".to_string(), Some(25)), "check_multiple_users should return correct result for existing user");
        assert_eq!(results[1], ("Dave".to_string(), None), "check_multiple_users should return correct result for non-existing user");

        // Test update_age_safely
        let updated = update_age_safely(ages.clone(), "Alice", 26);
        assert_eq!(updated.get("Alice"), Some(&26), "update_age_safely should update existing user's age");

        let no_update = update_age_safely(ages, "Dave", 35);
        assert_eq!(no_update.get("Dave"), None, "update_age_safely should not add new users");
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