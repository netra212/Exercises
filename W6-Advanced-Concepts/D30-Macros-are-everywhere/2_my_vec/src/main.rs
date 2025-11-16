#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

macro_rules! config_list {
    // TODO: Implement the config_list! macro that creates a Vec from a comma-separated list
    // - Use the pattern $($setting:expr),* to match any number of expressions
    // - Create a new Vec using Vec::new()
    // - Use $(...)* to repeat the push operation for each setting
    // Research: macro_rules!, repetition patterns, expression fragments
    ($($setting:expr),*) => {{
        let mut v = Vec::new();
        // TODO: Use $(...)* pattern to push each setting
        v
    }};
}

fn main() {
    let settings: Vec<&str> = config_list!["debug_mode", "max_retries", "timeout", "cache_enabled", "compression"];
    println!("{:?}", settings); // ["debug_mode", "max_retries", "timeout", "cache_enabled", "compression"]
}
