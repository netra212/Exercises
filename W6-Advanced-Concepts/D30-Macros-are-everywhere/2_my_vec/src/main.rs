#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

macro_rules! config_list {
    // TODO: use $($setting:expr),* repetition to push each setting into a Vec
    ($($setting:expr),*) => {{
        let mut v = Vec::new();
        // TODO: push each $setting with $(v.push($setting);)*
        v
    }};
}

fn main() {
    let settings: Vec<&str> = config_list!["debug_mode", "max_retries", "timeout", "cache_enabled", "compression"];
    println!("{:?}", settings); // ["debug_mode", "max_retries", "timeout", "cache_enabled", "compression"]
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// config_list! macro:
//   - The repetition $(...),* matches zero or more comma-separated items
//   - Inside the body, use $(v.push($setting);)* to repeat the push for each captured item
//   - Look up: macro_rules! repetition, $(...)*
