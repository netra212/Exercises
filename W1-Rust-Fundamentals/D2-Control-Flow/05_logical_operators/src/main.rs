#[cfg(test)]
mod setup;

fn main() {
    // TODO: Set correct boolean values for the picnic scenario (sunny=true, has_umbrella=false)
    let is_sunny = false;
    let has_umbrella = true;

    // TODO: Fix the condition to check for sunny weather AND no umbrella
    if is_sunny || has_umbrella {
        println!("Perfect weather for a picnic!");
    }

    // TODO: Set correct boolean values for the relaxing scenario (is_weekend=true, has_homework=false)
    let is_weekend = false;
    let has_homework = true;

    // TODO: Fix the condition to check for weekend OR no homework
    if is_weekend && has_homework {
        println!("Time to relax and have fun!");
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// logical conditions:
//   - `&&` requires both sides to be true; `||` requires at least one; `!` negates a value
//   - Look up: logical operators, boolean expressions
