#[cfg(test)]
mod setup;

// TODO: Define a macro named alert using macro_rules!
// Research: How to define a declarative macro with macro_rules!
// Hint: Use the pattern macro_rules! macro_name { ... }

// TODO: Add an empty pattern () => { ... } that prints "🔔 Alert: System notification"
// Research: Pattern matching in macros - the () pattern matches no arguments
// Hint: Use println!("🔔 Alert: System notification") in the expansion

// TODO: Add a second pattern ($level:expr) => { ... } that accepts a severity level
// Research: Fragment specifiers in macros - :expr captures an expression
// Hint: Use println!("🔔 Alert: {}", $level) in the expansion

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("🔔 System Alert Macro Example\n");

    // Before expansion:
    // alert!();
    // alert!("Critical");

    println!("\n// After expansion (what the compiler actually sees):");
    println!("// println!(\"🔔 Alert: System notification\");");
    println!("// println!(\"🔔 Alert: {{}}\", \"Critical\");");
}
