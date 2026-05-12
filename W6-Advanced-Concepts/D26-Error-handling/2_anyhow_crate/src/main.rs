#[cfg(test)]
mod setup;

use anyhow::{Context, Result};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

// WITHOUT anyhow - using String for errors
fn parse_price_without(input: &str) -> Result<f64, String> {
    let price = input
        .parse::<f64>()
        .map_err(|err| format!("Failed to parse: {}", err))?;

    if price <= 0.0 || price > 10000.0 {
        return Err("Price must be between $0 and $10,000".to_string());
    }

    Ok(price)
}

// WITH anyhow - simpler and better error context
fn parse_price_with(input: &str) -> Result<f64> {
    // TODO: parse the string to f64, adding context on failure
    let price = input.parse::<f64>().map_err(|e| anyhow::anyhow!("{}", e))?;

    // TODO: bail! early if price is out of range
    if price <= 0.0 || price > 10000.0 {
        return Err(anyhow::anyhow!("Invalid price"));
    }

    Ok(price)
}

fn main() {
    println!("=== WITHOUT ANYHOW ===\n");
    println!("Valid:   {:?}", parse_price_without("49.99"));
    println!("Invalid: {:?}", parse_price_without("abc"));
    println!("Out of range: {:?}\n", parse_price_without("15000"));

    println!("=== WITH ANYHOW ===\n");
    println!("Valid:   {:?}", parse_price_with("49.99"));
    println!("Invalid: {:?}", parse_price_with("abc"));
    println!("Out of range: {:?}", parse_price_with("15000"));
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// parse_price_with:
//   - Look up: anyhow::Context trait — it adds .context("message") on Result/Option
//   - Look up: anyhow::bail! — a shorthand for returning an Err with a formatted message
