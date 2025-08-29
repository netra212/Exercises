#[test]
fn test_blocking_task_implementation() {
    let source_code = get_source_code();

    // Check for blocking_task function with std::thread::sleep
    assert!(source_code.contains("fn blocking_task"),
            "Should have a blocking_task function");
    assert!(source_code.contains("std::thread::sleep"),
            "blocking_task should use std::thread::sleep for blocking behavior");
    assert!(source_code.contains("Duration::from_secs(2)"),
            "blocking_task should sleep for 2 seconds");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::blocking_task;
        let start = std::time::Instant::now();
        blocking_task(1);
        let elapsed = start.elapsed();
        assert!(elapsed.as_secs() >= 2,
                "blocking_task should block for at least 2 seconds");
    }
}

#[test]
fn test_non_blocking_task_implementation() {
    let source_code = get_source_code();

    // Check for async non_blocking_task function with tokio::time::sleep
    assert!(source_code.contains("async fn non_blocking_task"),
            "Should have an async non_blocking_task function");
    assert!(source_code.contains("tokio::time::sleep"),
            "non_blocking_task should use tokio::time::sleep for non-blocking behavior");
    assert!(source_code.contains(".await"),
            "non_blocking_task should await the sleep future");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::non_blocking_task;

        tokio::runtime::Runtime::new().unwrap().block_on(async {
            let start = std::time::Instant::now();
            non_blocking_task(1).await;
            let elapsed = start.elapsed();
            assert!(elapsed.as_secs() >= 2,
                    "non_blocking_task should wait for at least 2 seconds");
        });
    }
}

#[test]
fn test_blocking_sequential_execution() {
    let source_code = get_source_code();

    // Check for sequential blocking calls
    assert!(source_code.contains("blocking_task(1)"),
            "Should call blocking_task(1)");
    assert!(source_code.contains("blocking_task(2)"),
            "Should call blocking_task(2)");
    assert!(source_code.contains("blocking_task(3)"),
            "Should call blocking_task(3)");

    // Verify they're called sequentially (not in join! or spawn)
    let blocking_section = source_code.split("=== BLOCKING CODE ===").nth(1)
        .and_then(|s| s.split("=== NON-BLOCKING CODE ===").next())
        .expect("Should have blocking section");

    assert!(!blocking_section.contains("join!") && !blocking_section.contains("spawn"),
            "Blocking tasks should be called sequentially, not concurrently");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::blocking_task;
        let start = std::time::Instant::now();
        blocking_task(1);
        blocking_task(2);
        blocking_task(3);
        let elapsed = start.elapsed();
        // Sequential execution should take ~6 seconds (3 tasks × 2 seconds each)
        assert!(elapsed.as_secs() >= 6,
                "Sequential blocking tasks should take at least 6 seconds total");
    }
}

#[test]
fn test_non_blocking_concurrent_execution() {
    let source_code = get_source_code();

    // Check for tokio::join! with concurrent non-blocking calls
    assert!(source_code.contains("tokio::join!"),
            "Should use tokio::join! to run tasks concurrently");

    let non_blocking_section = source_code.split("=== NON-BLOCKING CODE ===").nth(1)
        .expect("Should have non-blocking section");

    assert!(non_blocking_section.contains("non_blocking_task(1)"),
            "Should call non_blocking_task(1)");
    assert!(non_blocking_section.contains("non_blocking_task(2)"),
            "Should call non_blocking_task(2)");
    assert!(non_blocking_section.contains("non_blocking_task(3)"),
            "Should call non_blocking_task(3)");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::non_blocking_task;

        tokio::runtime::Runtime::new().unwrap().block_on(async {
            let start = std::time::Instant::now();
            tokio::join!(
                non_blocking_task(1),
                non_blocking_task(2),
                non_blocking_task(3)
            );
            let elapsed = start.elapsed();
            // Concurrent execution should take ~2 seconds (all tasks run simultaneously)
            assert!(elapsed.as_secs() >= 2 && elapsed.as_secs() < 5,
                    "Concurrent non-blocking tasks should take ~2 seconds, not 6+ seconds");
        });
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
