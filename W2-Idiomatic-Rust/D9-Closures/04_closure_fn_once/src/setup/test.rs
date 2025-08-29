#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_consume_and_process_uses_move() {
    let source_code = get_source_code();
    let has_move = source_code.contains("move") && source_code.contains("join");
    assert!(has_move, "consume_and_process should use move keyword and join method");
}

#[test]
fn test_consume_and_process_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::consume_and_process;
        let data = vec!["hello".to_string(), "world".to_string(), "rust".to_string()];
        let processor = consume_and_process(data);
        let result = processor();
        assert_eq!(result, "hello, world, rust");

        let data2 = vec!["one".to_string(), "two".to_string()];
        let processor2 = consume_and_process(data2);
        let result2 = processor2();
        assert_eq!(result2, "one, two");

        let data3 = vec!["single".to_string()];
        let processor3 = consume_and_process(data3);
        let result3 = processor3();
        assert_eq!(result3, "single");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::consume_and_process;
        let data = vec!["hello".to_string(), "world".to_string(), "rust".to_string()];
        let processor = consume_and_process(data);
        let result = processor();
        assert_eq!(result, "hello, world, rust", "consume_and_process should process the data - implement the function!");

        let data2 = vec!["one".to_string(), "two".to_string()];
        let processor2 = consume_and_process(data2);
        let result2 = processor2();
        assert_eq!(result2, "one, two", "consume_and_process should work with different inputs!");

        let data3 = vec!["single".to_string()];
        let processor3 = consume_and_process(data3);
        let result3 = processor3();
        assert_eq!(result3, "single", "consume_and_process should handle single items!");
    }
}

#[test]
fn test_move_and_transform_uses_move_and_len() {
    let source_code = get_source_code();
    let has_move_and_len = source_code.contains("move") && source_code.contains(".len()");
    assert!(has_move_and_len, "move_and_transform should use move keyword and .len() method");
}

#[test]
fn test_move_and_transform_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::move_and_transform;
        let transformer = move_and_transform("hello".to_string());
        let (text, length) = transformer();
        assert_eq!(text, "hello");
        assert_eq!(length, 5);

        let transformer2 = move_and_transform("rust programming".to_string());
        let (text2, length2) = transformer2();
        assert_eq!(text2, "rust programming");
        assert_eq!(length2, 16);

        let transformer3 = move_and_transform("".to_string());
        let (text3, length3) = transformer3();
        assert_eq!(text3, "");
        assert_eq!(length3, 0);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::move_and_transform;
        let transformer = move_and_transform("hello".to_string());
        let (text, length) = transformer();
        assert_eq!(text, "hello", "move_and_transform should return the string - implement the function!");
        assert_eq!(length, 5, "move_and_transform should return string length - implement the function!");

        let transformer2 = move_and_transform("rust programming".to_string());
        let (text2, length2) = transformer2();
        assert_eq!(text2, "rust programming", "move_and_transform should work with different strings!");
        assert_eq!(length2, 16, "move_and_transform should calculate correct length!");

        let transformer3 = move_and_transform("".to_string());
        let (text3, length3) = transformer3();
        assert_eq!(text3, "", "move_and_transform should handle empty strings!");
        assert_eq!(length3, 0, "move_and_transform should return 0 for empty string!");
    }
}

#[test]
fn test_capture_environment_uses_struct_fields() {
    let source_code = get_source_code();
    let has_config_usage = source_code.contains("config.name") && source_code.contains("config.version");
    assert!(has_config_usage, "capture_environment should access config struct fields");
}

#[test]
fn test_capture_environment_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::{capture_environment, Config};
        let config = Config {
            name: "TestApp".to_string(),
            version: "1.0.0".to_string(),
            enabled: true,
        };
        let processor = capture_environment(config);
        let result = processor();
        assert!(result.summary.contains("TestApp"));
        assert!(result.summary.contains("1.0.0"));
        assert!(result.is_valid);

        let config2 = Config {
            name: "MyProgram".to_string(),
            version: "2.1.3".to_string(),
            enabled: false,
        };
        let processor2 = capture_environment(config2);
        let result2 = processor2();
        assert!(result2.summary.contains("MyProgram"));
        assert!(result2.summary.contains("2.1.3"));
        assert!(!result2.is_valid);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{capture_environment, Config};
        let config = Config {
            name: "TestApp".to_string(),
            version: "1.0.0".to_string(),
            enabled: true,
        };
        let processor = capture_environment(config);
        let result = processor();
        assert!(result.summary.contains("TestApp"), "capture_environment should generate summary with name - implement the function!");
        assert!(result.summary.contains("1.0.0"), "capture_environment should include version in summary!");
        assert!(result.is_valid, "capture_environment should generate valid result when enabled - implement the function!");

        let config2 = Config {
            name: "MyProgram".to_string(),
            version: "2.1.3".to_string(),
            enabled: false,
        };
        let processor2 = capture_environment(config2);
        let result2 = processor2();
        assert!(result2.summary.contains("MyProgram"), "capture_environment should work with different configs!");
        assert!(result2.summary.contains("2.1.3"), "capture_environment should include different versions!");
        assert!(!result2.is_valid, "capture_environment should respect enabled field!");
    }
}

#[test]
fn test_execute_once_calls_closure() {
    let source_code = get_source_code();
    let has_operation_call = source_code.contains("operation()");
    assert!(has_operation_call, "execute_once should call the operation closure");
}

#[test]
fn test_execute_once_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::execute_once;
        let result = execute_once(|| 42);
        assert_eq!(result, 42);

        let result2 = execute_once(|| "hello".to_string());
        assert_eq!(result2, "hello");

        let result3 = execute_once(|| vec![1, 2, 3]);
        assert_eq!(result3, vec![1, 2, 3]);

        let captured_value = String::from("captured");
        let result4 = execute_once(move || captured_value.len());
        assert_eq!(result4, 8);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::execute_once;
        let result = execute_once(|| 42);
        assert_eq!(result, 42, "execute_once should return closure result - implement the function!");

        let result2 = execute_once(|| "hello".to_string());
        assert_eq!(result2, "hello", "execute_once should work with string closures!");

        let result3 = execute_once(|| vec![1, 2, 3]);
        assert_eq!(result3, vec![1, 2, 3], "execute_once should work with vector closures!");

        let captured_value = String::from("captured");
        let result4 = execute_once(move || captured_value.len());
        assert_eq!(result4, 8, "execute_once should work with captured values!");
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