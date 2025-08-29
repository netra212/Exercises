#[test]
fn test_regular_function_implementation() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::regular_function;
        let result = regular_function();
        assert_eq!(result, 42, "regular_function should return 42");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_fn_def = source_code.contains("fn regular_function");
        let has_return = source_code.contains("42") || source_code.contains("i32");
        assert!(has_fn_def, "Should have regular_function defined");
        assert!(has_return, "Function should return an i32 value");
    }
}

#[test]
fn test_async_function_implementation() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::async_function;
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let result = runtime.block_on(async_function());
        assert_eq!(result, 42, "async_function should return 42");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_async_fn = source_code.contains("async fn async_function");
        let has_return = source_code.contains("42") || source_code.contains("i32");
        assert!(has_async_fn, "Should have async_function defined with async keyword");
        assert!(has_return, "Function should return an i32 value");
    }
}

#[test]
fn test_main_demonstrates_future_laziness() {
    let source_code = get_source_code();

    // Check that main is async and uses tokio
    let has_tokio_main = source_code.contains("#[tokio::main]") || source_code.contains("tokio::main");
    let has_async_main = source_code.contains("async fn main");

    // Check that the code demonstrates creating a future and awaiting it
    let has_await = source_code.contains(".await");
    let demonstrates_laziness = source_code.contains("async_function()") && has_await;

    assert!(has_tokio_main, "main should use #[tokio::main] attribute");
    assert!(has_async_main, "main should be an async function");
    assert!(demonstrates_laziness, "Should demonstrate creating a Future and awaiting it");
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
