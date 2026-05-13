#[cfg(test)]
mod setup;

fn main() {
    let weather = "sunny";

    match weather {
        // TODO: Match "sunny" and print an appropriate message
        "PLACEHOLDER1" => println!("Wrong message!"),

        // TODO: Match "rainy" and print an appropriate message
        "PLACEHOLDER2" => println!("Wrong message!"),

        // TODO: Match "snowy" and print an appropriate message
        "PLACEHOLDER3" => println!("Wrong message!"),

        // TODO: Add a wildcard arm to catch all other cases
        _ => println!("Wrong wildcard message!"),
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// match arms:
//   - Each arm is a pattern followed by `=>` and an expression
//   - The `_` wildcard matches anything not covered by earlier arms
//   - Look up: match expressions, wildcard pattern
