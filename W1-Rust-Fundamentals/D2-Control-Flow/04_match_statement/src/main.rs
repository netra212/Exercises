#[cfg(test)]
mod setup;

fn main() {
    let weather = "sunny";

    match weather {
        // TODO: Add correct match arm for "sunny" weather
        // Look up match expressions and pattern matching in Rust documentation
        "PLACEHOLDER1" => println!("Wrong message!"),

        // TODO: Add correct match arm for "rainy" weather
        // Look up match expressions and pattern matching in Rust documentation
        "PLACEHOLDER2" => println!("Wrong message!"),

        // TODO: Add correct match arm for "snowy" weather
        // Look up match expressions and pattern matching in Rust documentation
        "PLACEHOLDER3" => println!("Wrong message!"),

        // TODO: Add wildcard pattern to catch all other cases
        // Look up wildcard patterns in match expressions in Rust documentation
        _ => println!("Wrong wildcard message!"),
    }
}
