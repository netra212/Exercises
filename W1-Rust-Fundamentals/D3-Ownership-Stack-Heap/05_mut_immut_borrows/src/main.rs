#[cfg(test)]
mod setup;


fn main() {
    // TODO: Replace CART_PLACEHOLDER with the String "🛒 Cart: Apple"
    // Research: How to create a mutable String in Rust
    let mut cart = String::from("CART_PLACEHOLDER");

    // ✅ Multiple immutable borrows - checking cart contents
    // TODO: Replace "PLACEHOLDER_STRING" with &cart to create an immutable reference
    // Research: Immutable borrowing with & operator in Rust
    let customer1 = "PLACEHOLDER_STRING";
    let customer2 = "PLACEHOLDER_STRING";
    println!("Customer 1 viewing: {}", customer1);
    println!("Customer 2 viewing: {}", customer2);

    // ❌ Mixing mutable and immutable (uncomment to see the error)
    // let cashier = &mut cart;
    // println!("This won't compile: {}", cashier);

    // ✅ Fix: limit immutable borrow scope
    {
        // TODO: Replace "PLACEHOLDER_STRING" with &cart
        // Research: How scopes affect borrow lifetime in Rust
        let price_checker = "PLACEHOLDER_STRING";
        println!("Price checker reading: {}", price_checker);
    } // price_checker ends here

    // TODO: Replace temp_cart assignment with &mut cart to create a mutable reference
    // Research: Mutable borrowing with &mut operator in Rust
    let mut temp_cart = String::from("temporary");
    let cashier = &mut temp_cart;
    // TODO: Replace ITEM_PLACEHOLDER with ", Banana"
    // Research: String modification methods in Rust
    cashier.push_str("ITEM_PLACEHOLDER");
    println!("Cashier updated cart: {}", cashier);
}
