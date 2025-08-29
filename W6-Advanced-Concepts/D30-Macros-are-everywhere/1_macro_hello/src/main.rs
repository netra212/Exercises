#[cfg(test)]
mod setup;

// TODO: Define a macro named say_hello using macro_rules!
// Research: How to define a declarative macro with macro_rules!
// Hint: Use the pattern macro_rules! macro_name { ... }

// TODO: Add an empty pattern () => { ... } that prints "Hello!"
// Research: Pattern matching in macros - the () pattern matches no arguments
// Hint: Use println!("Hello!") in the expansion

// TODO: Add a second pattern ($name:expr) => { ... } that accepts a name
// Research: Fragment specifiers in macros - :expr captures an expression
// Hint: Use println!("Hello, {}!", $name) in the expansion

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("🎯 Simple Macro Example\n");

    // Before expansion:
    // say_hello!();
    // say_hello!("Alice");

    println!("\n// After expansion (what the compiler actually sees):");
    println!("// println!(\"Hello!\");");
    println!("// println!(\"Hello, {{}}\", \"Alice\");");
}
