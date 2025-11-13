#[cfg(test)]
mod setup;


fn main() {
    // TODO: Replace CART_PLACEHOLDER with the String "🛒 Cart: Apple"
    // Research: How to create a mutable String in Rust
    let mut cart = String::from("CART_PLACEHOLDER");

    // Multiple immutable borrows are allowed
    // TODO: Replace "PLACEHOLDER_STRING" with &cart to create an immutable reference
    // Research: Immutable borrowing with & operator in Rust
    let customer1 = "PLACEHOLDER_STRING";
    let customer2 = "PLACEHOLDER_STRING";
    println!("Customer 1 viewing: {}", customer1);
    println!("Customer 2 viewing: {}", customer2);

    // Limiting immutable borrow scope
    {
        // TODO: Replace "PLACEHOLDER_STRING" with &cart
        // Research: How scopes affect borrow lifetime in Rust
        let price_checker = "PLACEHOLDER_STRING";
        println!("Price checker reading: {}", price_checker);
    } // price_checker ends here

    // TODO: Create a mutable reference to the cart
    // Research: Mutable borrowing with &mut operator in Rust
    let mut dummy = String::from("temporary");
    let cashier = &mut dummy;
    // TODO: Add ", Banana" to the cart
    // Research: String modification methods in Rust

    println!("Cashier updated cart: {}", cashier);
}
