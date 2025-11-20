use super::{capture_environment, consume_and_process, execute_once, move_and_transform, Config};

#[test]
fn test_consume_and_process() {
    let data = vec!["hello".to_string(), "world".to_string(), "rust".to_string()];
    let processor = consume_and_process(data);

    let result = processor();

    assert!(result.contains("hello"));
    assert!(result.contains("world"));
    assert!(result.contains("rust"));
}

#[test]
fn test_consume_and_process_empty() {
    let data: Vec<String> = vec![];
    let processor = consume_and_process(data);

    let result = processor();

    assert_eq!(result, "");
}

#[test]
fn test_move_and_transform() {
    let transformer = move_and_transform("hello".to_string());

    let (text, length) = transformer();

    assert_eq!(text, "hello");
    assert_eq!(length, 5);
}

#[test]
fn test_capture_environment() {
    let config = Config {
        name: "TestApp".to_string(),
        version: "1.0.0".to_string(),
        enabled: true,
    };

    let env_processor = capture_environment(config);
    let result = env_processor();

    assert!(result.summary.contains("TestApp"));
    assert!(result.summary.contains("1.0.0"));
    assert_eq!(result.is_valid, true);
}

#[test]
fn test_execute_once() {
    let result = execute_once(|| 42);

    assert_eq!(result, 42);
}
