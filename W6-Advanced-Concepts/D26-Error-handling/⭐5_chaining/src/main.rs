fn parse(s: &str) -> Result<i32, String> {
    s.parse::<i32>().map_err(|_| "Invalid".to_string())
}

fn double(n: i32) -> Result<i32, String> {
    Ok(n * 2)
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    // and_then: chain if success
    let result1 = parse("5").and_then(double);
    println!("{:?}", result1);  // Ok(10)

    let result2 = parse("abc").and_then(double);
    println!("{:?}", result2);  // Err("Invalid")

    // or_else: fallback if error
    let result3 = parse("xyz").or_else(|_| Ok::<i32, String>(0));
    println!("{:?}", result3);  // Ok(0)
}
