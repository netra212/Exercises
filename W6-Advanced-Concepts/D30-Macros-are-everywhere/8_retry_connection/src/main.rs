#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

macro_rules! retry {
    // TODO: Implement the retry! macro that accepts:
    // - $code:expr - the code expression to retry
    // - times: $n:expr - the number of retry attempts
    //
    // The macro should:
    // 1. Create a mutable result variable to store the outcome
    // 2. Loop from attempt 1 to $n (inclusive)
    // 3. Match on the $code execution:
    //    - On Ok(val): store the value, break the loop
    //    - On Err(err) when attempt < $n: print error, continue retrying
    //    - On Err(err) when all attempts exhausted: print final message, return the error
    // 4. Return Ok with the unwrapped result if successful
    //
    // Research: macro_rules! syntax, expr fragments, pattern matching in macros
    ($code:expr, times: $n:expr) => {{
        // Your implementation here
        $code
    }};
}

fn unstable_operation() -> Result<String, &'static str> {
    // TODO: Implement a function that simulates a flaky network call
    // - Use rand::random::<bool>() to randomly succeed or fail
    // - Return Ok("Success!".to_string()) on success
    // - Return Err("Connection failed") on failure
    //
    // Research: rand::random, Result type, String vs &str
    Ok(String::new())
}

fn main() -> Result<(), &'static str> {
    println!("=== Retry Connection ===");

    // TODO: Use the retry! macro to call unstable_operation() with 3 retry attempts
    // - Call retry!(unstable_operation(), times: 3)
    // - Use the ? operator to propagate errors
    // - Print the result on success
    //
    // Research: Macro invocation syntax, ? operator

    Ok(())
}
