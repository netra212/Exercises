#[cfg(test)]
mod setup;

fn consume_and_process(data: Vec<String>) -> impl FnOnce() -> String {
    // TODO: Return a closure that joins the data into a single string
    || String::new()
}

fn move_and_transform(value: String) -> impl FnOnce() -> (String, usize) {
    // TODO: Return a closure that moves the value and returns (value, length)
    || (String::new(), 0)
}

#[derive(Debug)]
struct Config {
    name: String,
    version: String,
    enabled: bool,
}

#[derive(Debug)]
struct ProcessedResult {
    summary: String,
    is_valid: bool,
}

fn capture_environment(config: Config) -> impl FnOnce() -> ProcessedResult {
    // TODO: Return a closure that consumes config and returns a ProcessedResult
    || ProcessedResult {
        summary: String::new(),
        is_valid: false,
    }
}

fn execute_once(operation: impl FnOnce() -> i32) -> i32 {
    // TODO: Call the FnOnce closure and return its result
    0
}

fn main() {
    println!("=== FnOnce Trait Closures ===");

    // Test your implementations
    let data = vec!["hello".to_string(), "world".to_string(), "rust".to_string()];
    let processor = consume_and_process(data);
    println!("Processed: {}", processor());

    let transformer = move_and_transform("hello".to_string());
    let (text, length) = transformer();
    println!("Transformed: '{}' (length: {})", text, length);

    let config = Config {
        name: "TestApp".to_string(),
        version: "1.0.0".to_string(),
        enabled: true,
    };
    let env_processor = capture_environment(config);
    let result = env_processor();
    println!("Environment result: {:?}", result);

    let value = execute_once(|| 42);
    println!("Executed once: {}", value);
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// consume_and_process:
//   - Use move || data.join(", ") — the closure consumes `data` when called
//   - Look up: FnOnce, move closures, join()
//
// move_and_transform:
//   - Use move || { let len = value.len(); (value, len) }
//   - Look up: move semantics, FnOnce — can only be called once because value is moved
//
// capture_environment:
//   - Use move || ProcessedResult { summary: format!("{} v{}", config.name, config.version), is_valid: config.enabled }
//   - Look up: consuming closures, struct field access inside closure
//
// execute_once:
//   - Just call operation() and return its value
//   - Look up: calling FnOnce, why you can only call it once
