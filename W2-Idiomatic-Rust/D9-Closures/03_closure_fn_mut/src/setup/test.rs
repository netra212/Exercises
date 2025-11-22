#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_create_counter_uses_mutable_state() {
    let source_code = get_source_code();
    let has_mut = source_code.contains("mut") && source_code.contains("move");
    assert!(has_mut, "create_counter should use mutable state with move keyword");
}

#[test]
fn test_create_counter_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::create_counter;
        let mut counter = create_counter(5);
        assert_eq!(counter(), 6);
        assert_eq!(counter(), 7);
        assert_eq!(counter(), 8);
        assert_eq!(counter(), 9);

        let mut counter2 = create_counter(10);
        assert_eq!(counter2(), 11);
        assert_eq!(counter2(), 12);

        let mut counter3 = create_counter(0);
        assert_eq!(counter3(), 1);
        assert_eq!(counter3(), 2);
        assert_eq!(counter3(), 3);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::create_counter;
        let mut counter = create_counter(5);
        let first = counter();
        let second = counter();
        let third = counter();
        assert_eq!(first, 6, "create_counter should increment on each call - implement the function!");
        assert_eq!(second, 7, "create_counter should increment on each call - implement the function!");
        assert_eq!(third, 8, "create_counter should maintain state between calls!");

        let mut counter2 = create_counter(10);
        assert_eq!(counter2(), 11, "create_counter should work with different initial values!");
        assert_eq!(counter2(), 12, "create_counter should continue incrementing!");

        let mut counter3 = create_counter(0);
        assert_eq!(counter3(), 1, "create_counter should work starting from zero!");
        assert_eq!(counter3(), 2, "create_counter state should persist across calls!");
    }
}

#[test]
fn test_accumulate_values_uses_mutable_sum() {
    let source_code = get_source_code();
    let has_mut_sum = source_code.contains("mut sum") || source_code.contains("mut") && source_code.contains("+=");
    assert!(has_mut_sum, "accumulate_values should use mutable sum variable");
}

#[test]
fn test_accumulate_values_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::accumulate_values;
        let values = vec![1, 2, 3, 4, 5];
        let mut accumulator = accumulate_values(&values);
        assert_eq!(accumulator(10), 25);
        assert_eq!(accumulator(20), 45);
        assert_eq!(accumulator(5), 50);
        assert_eq!(accumulator(0), 50);

        let values2 = vec![2, 4, 6];
        let mut accumulator2 = accumulate_values(&values2);
        assert_eq!(accumulator2(5), 17);
        assert_eq!(accumulator2(10), 27);
        assert_eq!(accumulator2(3), 30);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::accumulate_values;
        let values = vec![1, 2, 3, 4, 5];
        let mut accumulator = accumulate_values(&values);
        let first = accumulator(10);
        let second = accumulator(20);
        let third = accumulator(5);
        assert_eq!(first, 25, "accumulate_values should start with sum of values (15) + first value (10) = 25 - implement the function!");
        assert_eq!(second, 45, "accumulate_values should maintain running sum (25 + 20 = 45) - implement the function!");
        assert_eq!(third, 50, "accumulate_values should continue accumulating (45 + 5 = 50)!");

        let values2 = vec![2, 4, 6];
        let mut accumulator2 = accumulate_values(&values2);
        assert_eq!(accumulator2(5), 17, "accumulate_values should start with sum of values2 (12) + 5 = 17!");
        assert_eq!(accumulator2(10), 27, "accumulate_values should maintain separate state (17 + 10 = 27)!");
    }
}

#[test]
fn test_create_history_tracker_uses_mutable_vector() {
    let source_code = get_source_code();
    let has_mut_vec = source_code.contains("mut history") || source_code.contains("Vec::new()");
    assert!(has_mut_vec, "create_history_tracker should use mutable vector to track history");
}

#[test]
fn test_create_history_tracker_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::create_history_tracker;
        let mut tracker = create_history_tracker();
        let result1 = tracker("first".to_string());
        assert_eq!(result1.len(), 1);
        assert_eq!(result1, vec!["first"]);

        let result2 = tracker("second".to_string());
        assert_eq!(result2.len(), 2);
        assert_eq!(result2, vec!["first", "second"]);

        let result3 = tracker("third".to_string());
        assert_eq!(result3, vec!["first", "second", "third"]);

        let mut tracker2 = create_history_tracker();
        let result4 = tracker2("new".to_string());
        assert_eq!(result4, vec!["new"]);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::create_history_tracker;
        let mut tracker = create_history_tracker();
        let result1 = tracker("first".to_string());
        let result2 = tracker("second".to_string());
        let result3 = tracker("third".to_string());
        assert_eq!(result1.len(), 1, "create_history_tracker should grow history - implement the function!");
        assert_eq!(result2.len(), 2, "create_history_tracker should grow history - implement the function!");
        assert_eq!(result1, vec!["first"], "create_history_tracker should store correct values!");
        assert_eq!(result2, vec!["first", "second"], "create_history_tracker should maintain order!");
        assert_eq!(result3, vec!["first", "second", "third"], "create_history_tracker should continue growing!");

        let mut tracker2 = create_history_tracker();
        let result4 = tracker2("new".to_string());
        assert_eq!(result4, vec!["new"], "create_history_tracker should create independent trackers!");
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