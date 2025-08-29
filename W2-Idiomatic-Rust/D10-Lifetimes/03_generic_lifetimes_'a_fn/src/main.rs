#[cfg(test)]
mod setup;

fn find_shorter_string<'a>(first: &'a str, second: &'a str) -> &'a str {
    // TODO: Return a reference to the shorter string
    // Research: How to write function signatures with lifetime parameters for multiple inputs?
    ""
}

fn choose_string<'a>(condition: bool, option1: &'a str, option2: &'a str) -> &'a str {
    // TODO: Return one of the two strings based on the condition
    // Research: How do lifetime annotations work with conditional returns?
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
