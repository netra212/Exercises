#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

macro_rules! retry {
    // TODO: loop up to $n times, break on Ok, print and continue on Err, return Err when exhausted
    ($code:expr, times: $n:expr) => {{
        $code // placeholder — implement the retry loop
    }};
}

fn unstable_operation() -> Result<String, &'static str> {
    // TODO: randomly return Ok("Success!") or Err("Connection failed") using rand::random::<bool>()
    Ok(String::new())
}

fn main() -> Result<(), &'static str> {
    println!("=== Retry Connection ===");

    // TODO: call retry!(unstable_operation(), times: 3) and print the result with ?
    Ok(())
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// retry! macro:
//   - Create a local mut result, loop from 1..=$n, match $code on each iteration
//   - Look up: macro_rules! expr fragment, loop/break, Rust match
//
// unstable_operation:
//   - rand::random::<bool>() returns true or false with equal probability
//   - Look up: rand crate, random()
