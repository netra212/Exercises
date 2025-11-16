use W6_D27_05_doctest::{calculate_total, format_price};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("=== Price Formatting ===\n");
    println!("Price 49.99: {}", format_price(49.99));
    println!("Price 1000.0: {}", format_price(1000.0));

    println!("\n=== Calculate Total ===\n");
    println!("3 items at $49.99 each: {:?}", calculate_total(49.99, 3));
    println!("0 items at $49.99 each: {:?}", calculate_total(49.99, 0));

    println!("\nRun `cargo test` to run doctests!");
}
