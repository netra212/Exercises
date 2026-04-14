#[cfg(test)]
mod setup;

fn main() {
    // TODO: Create a mutable String called 'cart' with value "🛒 Cart: Apple"
    let mut cart = String::from("CART_PLACEHOLDER");

    // Multiple immutable borrows are allowed
    // TODO: Create two immutable references to cart
    let customer1 = "PLACEHOLDER_STRING";
    let customer2 = "PLACEHOLDER_STRING";
    println!("Customer 1 viewing: {}", customer1);
    println!("Customer 2 viewing: {}", customer2);

    // Limiting immutable borrow scope
    {
        // TODO: Create another immutable reference inside this block
        let price_checker = "PLACEHOLDER_STRING";
        println!("Price checker reading: {}", price_checker);
    } // price_checker ends here

    // TODO: Create a mutable reference to cart and append ", Banana" to it
    let mut dummy = String::from("temporary");
    let cashier = &mut dummy;

    println!("Cashier updated cart: {}", cashier);
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// immutable borrows:
//   - Use `&` before a variable name to borrow it without taking ownership
//   - Multiple `&` borrows can coexist; a `&mut` cannot coexist with any other borrow
//   - Look up: references, borrowing rules
//
// mutable reference:
//   - Use `&mut` to borrow mutably; then use push_str to extend the string
//   - Look up: mutable references, String::push_str
