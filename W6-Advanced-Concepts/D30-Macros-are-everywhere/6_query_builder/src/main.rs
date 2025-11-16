#[cfg(test)]
mod setup;

macro_rules! access_log {
    // TODO: Implement the basic access_log! pattern that takes only a table name
    // Research: How to define a macro_rules! with a single pattern that matches an expression
    // Hint: Use format!("SELECT * FROM {}", $table)
    ($table:expr) => {
        // Your code here
        String::new()
    };
    // TODO: Implement the WHERE clause pattern
    // Research: How to add multiple arms to a macro with pattern matching
    // Hint: Use format!("SELECT * FROM {} WHERE {}", $table, $condition)
    ($table:expr, where $condition:expr) => {
        // Your code here
        String::new()
    };
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    let query1 = access_log!("api_requests");
    let query2 = access_log!("api_requests", where "status_code = 403");

    println!("{}", query1); // SELECT * FROM api_requests
    println!("{}", query2); // SELECT * FROM api_requests WHERE status_code = 403
}
