#[cfg(test)]
mod setup;

// TODO: define an `alert!` macro with two arms: () prints a default message, ($level:expr) prints the level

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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// alert! macro:
//   - macro_rules! supports multiple arms separated by semicolons
//   - () matches a call with no arguments; ($x:expr) matches one expression
//   - Look up: macro_rules!, fragment specifiers (:expr, :ident, :tt)
