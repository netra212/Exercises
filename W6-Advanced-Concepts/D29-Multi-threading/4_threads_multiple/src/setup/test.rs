#[test]
fn test_single_editor_implementation() {
    let source_code = get_source_code();
    let has_instant = source_code.contains("Instant::now()");
    let has_edit_calls = source_code.contains("edit_scene")
        && source_code.contains("add_sound_effects")
        && source_code.contains("color_grade");
    let has_elapsed = source_code.contains("elapsed");

    assert!(has_instant && has_edit_calls && has_elapsed,
            "single_editor should create Instant, call all post-production functions sequentially, and measure elapsed time");
}

#[test]
fn test_production_team_implementation() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use std::time::Instant;
        use crate::setup::solution::production_team;

        let start = Instant::now();
        production_team();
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
                "production_team should use thread::spawn to create threads and .join() to wait for them");
    }
}

#[test]
fn test_edit_functions() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use std::time::Instant;
        use crate::setup::solution::{edit_scene, add_sound_effects, color_grade};

        let start = Instant::now();
        edit_scene();
        let scene_time = start.elapsed();
        assert!(scene_time.as_secs() >= 2 && scene_time.as_secs() <= 4,
                "edit_scene should take approximately 3 seconds");

        let start = Instant::now();
        add_sound_effects();
        let sound_time = start.elapsed();
        assert!(sound_time.as_secs() >= 3 && sound_time.as_secs() <= 5,
                "add_sound_effects should take approximately 4 seconds");

        let start = Instant::now();
        color_grade();
        let color_time = start.elapsed();
        assert!(color_time.as_secs() >= 1 && color_time.as_secs() <= 3,
                "color_grade should take approximately 2 seconds");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_sleep = source_code.contains("thread::sleep") || source_code.contains("sleep");
        let has_duration = source_code.contains("Duration");

        assert!(has_sleep && has_duration,
                "edit_* functions should use thread::sleep with Duration to simulate production time");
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
