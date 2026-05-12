use anyhow::{Context, Result};

// WITHOUT anyhow - using String for errors
// Problems:
// - Must specify error type explicitly: Result<i32, String>
// - Verbose error conversion with map_err()
// - Manual return Err(...) for validation errors
fn parse_age_without(input: &str) -> Result<i32, String> {
    let age = input
        .parse::<i32>()
        .map_err(|err| format!("Failed to parse: {}", err))?;

    if age < 0 || age > 150 {
        return Err("Age must be between 0 and 150".to_string());
    }

    Ok(age)
}

// WITH anyhow - simpler and better error context
fn parse_age_with(input: &str) -> Result<i32> {
    let age = input.parse::<i32>().context("Failed to parse")?;

    if age < 0 || age > 150 {
        anyhow::bail!("Age must be between 0 and 150");
    }

    Ok(age)
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("=== WITHOUT ANYHOW ===\n");
    println!("Valid:   {:?}", parse_age_without("25"));
    println!("Invalid: {:?}", parse_age_without("abc"));
    println!("Out of range: {:?}\n", parse_age_without("200"));

    println!("=== WITH ANYHOW ===\n");
    println!("Valid:   {:?}", parse_age_with("25"));
    println!("Invalid: {:?}", parse_age_with("abc"));
    println!("Out of range: {:?}", parse_age_with("200"));
}
