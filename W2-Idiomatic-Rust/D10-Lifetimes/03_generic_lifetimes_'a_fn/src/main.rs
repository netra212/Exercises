#[cfg(test)]
mod setup;

fn find_shorter_string<'a>(first: &'a str, second: &'a str) -> &'a str {
    // TODO: Return a reference to the shorter of the two strings
    ""
}

fn choose_string<'a>(condition: bool, option1: &'a str, option2: &'a str) -> &'a str {
    // TODO: Return option1 if condition is true, otherwise option2
    ""
}

fn main() {
    println!("=== Generic Lifetime Functions ===");

    let str1 = "hello";
    let str2 = "programming";
    let shorter = find_shorter_string(str1, str2);
    println!("Shorter string: {}", shorter);

    let choice = choose_string(true, "first option", "second option");
    println!("Chosen: {}", choice);
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// find_shorter_string:
//   - Use: if first.len() <= second.len() { first } else { second }
//   - Look up: 'a lifetime parameter, why both inputs need the same lifetime
//
// choose_string:
//   - Use: if condition { option1 } else { option2 }
//   - Look up: lifetime annotations, why the return lifetime ties to the inputs
