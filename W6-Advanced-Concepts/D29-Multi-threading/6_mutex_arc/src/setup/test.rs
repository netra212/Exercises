#[test]
fn test_arc_mutex_wrapper() {
    let source_code = get_source_code();

    // Check for Arc::new(Mutex::new()) pattern
    let has_arc_mutex = source_code.contains("Arc::new(Mutex::new(");
    assert!(
        has_arc_mutex,
        "Should wrap shared data with Arc::new(Mutex::new()) for thread-safe sharing"
    );

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::increment_counter;
        let result = increment_counter();
        assert_eq!(result, 10, "Counter should be incremented to 10 by all threads");
    }
}

#[test]
fn test_arc_clone_usage() {
    let source_code = get_source_code();

    // Check for Arc::clone usage
    let has_arc_clone = source_code.contains("Arc::clone(");
    assert!(
        has_arc_clone,
        "Should use Arc::clone() to share ownership with each thread"
    );

    #[cfg(all(feature = "solution", solution_exists))]
    {
        // The solution compiles and runs, which proves Arc::clone works correctly
        use crate::setup::solution::increment_counter;
        let result = increment_counter();
        assert!(result > 0, "Threads should successfully increment the counter");
    }
}

#[test]
fn test_mutex_lock_usage() {
    let source_code = get_source_code();

    // Check for .lock() usage
    let has_lock = source_code.contains(".lock()");
    assert!(
        has_lock,
        "Should use .lock() to acquire the mutex lock before accessing data"
    );

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::increment_counter;
        let result = increment_counter();
        assert_eq!(result, 10, "Mutex should prevent race conditions");
    }
}

#[test]
fn test_dereference_modification() {
    let source_code = get_source_code();

    // Check for dereference operator to modify locked data
    let has_deref_modification = source_code.contains("*") &&
                                  (source_code.contains("*num") ||
                                   source_code.contains("*my_turn") ||
                                   source_code.contains("*counter"));
    assert!(
        has_deref_modification,
        "Should use dereference operator (*) to modify the data inside the Mutex"
    );

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::increment_counter;
        let result = increment_counter();
        assert_eq!(result, 10, "Should successfully modify shared data");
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
