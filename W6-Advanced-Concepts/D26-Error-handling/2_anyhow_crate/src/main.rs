#[cfg(test)]
mod setup;

use anyhow::{Context, Result};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

// WITHOUT anyhow - using String for errors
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
    // TODO: Use .context() to add error context when parsing the string to i32
    // Research: How to use the .context() method from anyhow
    let age = input.parse::<i32>().map_err(|e| anyhow::anyhow!("{}", e))?;

    // TODO: Use anyhow::bail!() to return an error if age is out of range
    // Research: The bail! macro for early returns with custom error messages
    if age < 0 || age > 150 {
        return Err(anyhow::anyhow!("Invalid age"));
    }

    Ok(age)
}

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
