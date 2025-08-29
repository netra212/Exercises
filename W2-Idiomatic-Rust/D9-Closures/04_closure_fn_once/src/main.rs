#[cfg(test)]
mod setup;

fn consume_and_process(data: Vec<String>) -> impl FnOnce() -> String {
    // TODO: Create a closure that consumes the data and processes it into a single string
    // Research: Look up FnOnce trait and ownership transfer in closures
    || String::new()
}

fn move_and_transform(value: String) -> impl FnOnce() -> (String, usize) {
    // TODO: Return a closure that moves the value and returns it with its length
    // Research: Look up move semantics and FnOnce trait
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
    // TODO: Create a closure that captures and consumes the config to produce a result
    // Research: Look up consuming closures and struct ownership transfer
    || ProcessedResult {
        summary: String::new(),
        is_valid: false,
    }
}

fn execute_once(operation: impl FnOnce() -> i32) -> i32 {
    // TODO: Execute a FnOnce closure and return its result
    // Research: Look up how to call FnOnce closures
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
