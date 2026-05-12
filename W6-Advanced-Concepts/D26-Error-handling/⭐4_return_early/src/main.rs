fn validate_user(username: &str, email: &str, age: i32) -> Result<String, String> {
    // Check username - return immediately if invalid
    if username.len() < 3 {
        return Err("Username too short".to_string());
    }

    // Check email - return immediately if invalid
    if !email.contains('@') {
        return Err("Email invalid".to_string());
    }

    // Check age - return immediately if invalid
    if age < 18 {
        return Err("Age too low".to_string());
    }

    // All checks passed
    Ok("User is valid".to_string())
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    // Test with multiple problems - only first error is returned
    println!("{:?}", validate_user("ab", "bad", 15));

    // Test with one problem
    println!("{:?}", validate_user("alice", "bad", 25));

    // Test with valid data
    println!("{:?}", validate_user("alice", "alice@example.com", 25));
}
