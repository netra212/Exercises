// Define a macro
macro_rules! say_hello {
    // Pattern matching: () means no arguments
    () => {
        // What the macro expands to
        println!("Hello!")
    };

    // Pattern matching: ($name:expr) means one expression
    ($name:expr) => {
        println!("Hello, {}!", $name)
    };
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("🎯 Simple Macro Example\n");

    // Before expansion:
    say_hello!();
    say_hello!("Alice");

    println!("\n// After expansion (what the compiler actually sees):");
    println!("// println!(\"Hello!\");");
    println!("// println!(\"Hello, {{}}\", \"Alice\");");
}
