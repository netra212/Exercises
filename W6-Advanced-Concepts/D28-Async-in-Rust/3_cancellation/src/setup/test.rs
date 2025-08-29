#[test]
fn test_spawn_task() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        // Test that solution can spawn and run tasks
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            use crate::setup::solution::long_running_task;
            let task = tokio::spawn(long_running_task(99));
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
            task.abort();
            let result = task.await;
            assert!(result.is_err(), "Aborted task should return Err");
        });
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_spawn = source_code.contains("tokio::spawn");
        assert!(has_spawn, "Code should use tokio::spawn to create a task handle");
    }
}

#[test]
fn test_abort_task() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            use crate::setup::solution::long_running_task;
            let task = tokio::spawn(long_running_task(99));
            task.abort();
            let result = task.await;
            assert!(result.is_err(), "Task should be cancelled");
            if let Err(e) = result {
                assert!(e.is_cancelled(), "Error should indicate cancellation");
            }
        });
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_abort = source_code.contains(".abort()");
        assert!(has_abort, "Code should call .abort() to cancel the task");
    }
}

#[test]
fn test_match_cancellation() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            use crate::setup::solution::long_running_task;
            let task = tokio::spawn(long_running_task(99));
            task.abort();
            let result = task.await;

            match result {
                Ok(_) => panic!("Task should not complete normally"),
                Err(e) if e.is_cancelled() => {
                    // This is the expected path
                }
                Err(_) => panic!("Error should be cancellation"),
            }
        });
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_match = source_code.contains("match") && source_code.contains("task.await");
        let has_is_cancelled = source_code.contains("is_cancelled()");
        assert!(has_match || has_is_cancelled,
                "Code should match on task result and handle cancellation with is_cancelled()");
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
