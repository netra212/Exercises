use validator::Validate;

// Using validator crate for struct validation
// Benefits:
// ✅ Declarative validation with derive macros
// ✅ Built-in validators (email, length, range, etc.)
// ✅ Detailed error messages per field
#[derive(Debug, Validate)]
struct User {
    #[validate(length(min = 3))]
    username: String,

    #[validate(email)]
    email: String,

    #[validate(range(min = 18))]
    age: u8,
}

fn create_user(username: &str, email: &str, age: u8) -> Result<User, validator::ValidationErrors> {
    let user = User {
        username: username.to_string(),
        email: email.to_string(),
        age,
    };

    user.validate()?;
    Ok(user)
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("=== VALID USER ===");
    match create_user("alice", "alice@example.com", 25) {
        Ok(user) => println!("✓ User created: {}", user.username),
        Err(err) => println!("✗ Validation failed:\n{}", err),
    }

    println!("\n=== INVALID USERNAME (too short) ===");
    match create_user("ab", "bob@example.com", 30) {
        Ok(user) => println!("✓ User created: {}", user.username),
        Err(err) => println!("✗ Validation failed:\n{}", err),
    }

    println!("\n=== INVALID EMAIL ===");
    match create_user("charlie", "not-an-email", 28) {
        Ok(user) => println!("✓ User created: {}", user.username),
        Err(err) => println!("✗ Validation failed:\n{}", err),
    }

    println!("\n=== INVALID AGE (too young) ===");
    match create_user("diana", "diana@example.com", 15) {
        Ok(user) => println!("✓ User created: {}", user.username),
        Err(err) => println!("✗ Validation failed:\n{}", err),
    }
}
