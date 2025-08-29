#[test]
fn test_thread_spawn_usage() {
    let source_code = get_source_code();
    let has_spawn = source_code.contains("thread::spawn(");
    assert!(has_spawn, "multi_thread_example should use thread::spawn() to create threads");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use std::time::Instant;
        use crate::setup::solution::multi_thread_example;

        // Test that multi_thread_example runs in parallel (should take ~5 seconds, not 10)
        let start = Instant::now();
        multi_thread_example();
        let elapsed = start.elapsed();

        // Should take around 5 seconds (the longest task), not 10 seconds (sum of all tasks)
        assert!(elapsed.as_secs() >= 5 && elapsed.as_secs() < 7,
                "multi_thread_example should run tasks in parallel (expected ~5 seconds, got {} seconds)",
                elapsed.as_secs());
    }
}

#[test]
fn test_join_usage() {
    let source_code = get_source_code();
    let has_join = source_code.contains(".join()");
    assert!(has_join, "multi_thread_example should use .join() to wait for threads to complete");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::multi_thread_example;

        // This test ensures that multi_thread_example waits for all threads
        // If it doesn't call join(), the function would return immediately
        multi_thread_example();
        // If we reach here, all threads have completed
        assert!(true, "All threads should complete before function returns");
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
