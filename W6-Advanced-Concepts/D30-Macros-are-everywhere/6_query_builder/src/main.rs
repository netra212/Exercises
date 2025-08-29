#[cfg(test)]
mod setup;

macro_rules! select {
    // TODO: Implement the basic select! pattern that takes only a table name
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
    let query1 = select!("users");
    let query2 = select!("users", where "age > 18");

    println!("{}", query1); // SELECT * FROM users
    println!("{}", query2); // SELECT * FROM users WHERE age > 18
}
