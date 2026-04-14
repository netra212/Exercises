macro_rules! retry {
    ($code:expr, times: $n:expr) => {{
        let mut result = None;
        for attempt in 1..=$n {
            match $code {
                Ok(val) => {
                    result = Some(val);
                    break;
                }
                Err(e) if attempt < $n => {
                    println!("Attempt {} failed: {:?}", attempt, e);
                    continue;
                }
                Err(e) => {
                    println!("All {} attempts failed", $n);
                    return Err(e);
                }
            }
        }
        Ok(result.unwrap())
    }};
}

fn unstable_operation() -> Result<String, &'static str> {
    // Simulates a flaky network call
    if rand::random::<bool>() {
        Ok("Success!".to_string())
    } else {
        Err("Connection failed")
    }
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() -> Result<(), &'static str> {
    let result = retry!(unstable_operation(), times: 3)?;
    println!("Got: {}", result);
    Ok(())
}
