#[test]
fn test_single_chef_implementation() {
    let source_code = get_source_code();
    let has_instant = source_code.contains("Instant::now()");
    let has_cook_calls = source_code.contains("cook_burger")
        && source_code.contains("cook_pasta")
        && source_code.contains("cook_salad");
    let has_elapsed = source_code.contains("elapsed");

    assert!(has_instant && has_cook_calls && has_elapsed,
            "single_chef should create Instant, call all cook functions sequentially, and measure elapsed time");
}

#[test]
fn test_multiple_chefs_implementation() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use std::time::Instant;
        use crate::setup::solution::multiple_chefs;

        let start = Instant::now();
        multiple_chefs();
        let duration = start.elapsed();

        // Parallel execution should take around 4 seconds (longest task)
        // Sequential would take 9 seconds (3+4+2)
        assert!(duration.as_secs() < 7,
                "Parallel execution should be significantly faster than sequential (should take ~4s, not 9s)");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_thread_spawn = source_code.contains("thread::spawn");
        let has_join = source_code.contains(".join()");

        assert!(has_thread_spawn && has_join,
                "multiple_chefs should use thread::spawn to create threads and .join() to wait for them");
    }
}

#[test]
fn test_cook_functions() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use std::time::Instant;
        use crate::setup::solution::{cook_burger, cook_pasta, cook_salad};

        let start = Instant::now();
        cook_burger();
        let burger_time = start.elapsed();
        assert!(burger_time.as_secs() >= 2 && burger_time.as_secs() <= 4,
                "cook_burger should take approximately 3 seconds");

        let start = Instant::now();
        cook_pasta();
        let pasta_time = start.elapsed();
        assert!(pasta_time.as_secs() >= 3 && pasta_time.as_secs() <= 5,
                "cook_pasta should take approximately 4 seconds");

        let start = Instant::now();
        cook_salad();
        let salad_time = start.elapsed();
        assert!(salad_time.as_secs() >= 1 && salad_time.as_secs() <= 3,
                "cook_salad should take approximately 2 seconds");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_sleep = source_code.contains("thread::sleep") || source_code.contains("sleep");
        let has_duration = source_code.contains("Duration");

        assert!(has_sleep && has_duration,
                "cook_* functions should use thread::sleep with Duration to simulate cooking time");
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
