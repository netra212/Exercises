#[cfg(test)]
mod setup;

macro_rules! access_log {
    // TODO: return a "SELECT * FROM $table" string
    ($table:expr) => {
        String::new() // replace with format!(...)
    };
    // TODO: return a "SELECT * FROM $table WHERE $condition" string
    ($table:expr, where $condition:expr) => {
        String::new() // replace with format!(...)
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// access_log! macro:
//   - Use format!() inside the macro expansion to build the SQL string
//   - The where keyword in the second arm is a literal token in the pattern, not a Rust keyword
//   - Look up: macro_rules! multi-arm patterns, literal tokens
