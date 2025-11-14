#[cfg(test)]
mod setup;

mod product;
mod catalog;
mod cart;

use catalog::Catalog;
use cart::Cart;

fn main() {
    println!("=== Shopping Cart with Lifetimes ===\n");

    // Create a catalog and add products
    let mut catalog = Catalog::new();
    catalog.add_product(1, "Rust Programming Book", 49.99);
    catalog.add_product(2, "Mechanical Keyboard", 129.99);
    catalog.add_product(3, "USB-C Cable", 12.99);
    catalog.add_product(4, "Coffee Mug", 15.99);

    println!("Catalog created with 4 products");

    // Create a cart and add products to it
    // Note: Cart holds REFERENCES to products in the catalog
    let mut cart = Cart::new();

    if let Some(product) = catalog.find_product(1) {
        cart.add_item(product);
        println!("Added product ID 1 to cart");
    }

    if let Some(product) = catalog.find_product(2) {
        cart.add_item(product);
        println!("Added product ID 2 to cart");
    }

    if let Some(product) = catalog.find_product(3) {
        cart.add_item(product);
        println!("Added product ID 3 to cart");
    }

    println!("\n--- Cart Summary ---");
    println!("Cart total: ${:.2}", cart.calculate_total());

    println!("\n💡 Key Lifetime Concept:");
    println!("The cart holds REFERENCES to products in the catalog.");
    println!("This means the cart cannot outlive the catalog!");
    println!("Rust's lifetime system enforces this at compile time.");

    // Key lifetime concept: The cart cannot outlive the catalog!
    // Try uncommenting this to see the compiler error:
    // let cart2 = create_cart_with_local_catalog(); // Won't compile!
}

// This function demonstrates why lifetimes matter
// Uncommenting this will cause a compile error
/*
fn create_cart_with_local_catalog() -> Cart {
    let catalog = Catalog::new();
    // catalog.add_product(...);

    let mut cart = Cart::new();
    // cart.add_item(catalog.find_product(1).unwrap());

    cart // ERROR: cart contains references to catalog, which is dropped here!
}
*/
