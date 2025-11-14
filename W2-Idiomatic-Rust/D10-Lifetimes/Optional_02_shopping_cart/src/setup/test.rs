#[cfg(feature = "solution")]
#[path = "solution_product.rs"]
mod solution_product;

#[cfg(feature = "solution")]
#[path = "solution_catalog.rs"]
mod solution_catalog;

#[cfg(feature = "solution")]
#[path = "solution_cart.rs"]
mod solution_cart;

#[cfg(feature = "solution")]
use solution_product::Product;
#[cfg(feature = "solution")]
use solution_catalog::Catalog;
#[cfg(feature = "solution")]
use solution_cart::Cart;

#[cfg(not(feature = "solution"))]
use crate::product::Product;
#[cfg(not(feature = "solution"))]
use crate::catalog::Catalog;
#[cfg(not(feature = "solution"))]
use crate::cart::Cart;

// === Product Tests ===

#[test]
fn test_product_creation() {
    let product = Product::new(1, "Test Product", 99.99);
    assert_eq!(product.id, 1);
    assert_eq!(product.name, "Test Product");
    assert_eq!(product.price, 99.99);
}

// === Catalog Tests ===

#[test]
fn test_catalog_creation() {
    let catalog = Catalog::new();
    assert_eq!(catalog.find_product(1), None);
}

#[test]
fn test_catalog_add_and_find() {
    let mut catalog = Catalog::new();
    catalog.add_product(1, "Mouse", 49.99);
    catalog.add_product(2, "Keyboard", 99.99);

    let product = catalog.find_product(2);
    assert!(product.is_some());
    assert_eq!(product.unwrap().id, 2);
    assert_eq!(product.unwrap().name, "Keyboard");

    assert!(catalog.find_product(999).is_none());
}

// === Cart Tests ===

#[test]
fn test_cart_creation() {
    let cart: Cart = Cart::new();
    assert_eq!(cart.calculate_total(), 0.0);
}

#[test]
fn test_cart_add_and_total() {
    let mut catalog = Catalog::new();
    catalog.add_product(1, "Product A", 25.00);
    catalog.add_product(2, "Product B", 35.50);
    catalog.add_product(3, "Product C", 10.00);

    let mut cart = Cart::new();
    cart.add_item(catalog.find_product(1).unwrap());
    cart.add_item(catalog.find_product(2).unwrap());
    cart.add_item(catalog.find_product(3).unwrap());

    assert_eq!(cart.calculate_total(), 70.50);
}

#[test]
fn test_cart_multiple_same_item() {
    let mut catalog = Catalog::new();
    catalog.add_product(1, "Product A", 10.00);

    let mut cart = Cart::new();
    cart.add_item(catalog.find_product(1).unwrap());
    cart.add_item(catalog.find_product(1).unwrap()); // Add same product again

    assert_eq!(cart.calculate_total(), 20.00);
}

// === Lifetime Validation Tests ===

#[test]
fn test_cart_lifetime_tied_to_catalog() {
    // This test demonstrates that cart references are valid
    // as long as the catalog exists
    let mut catalog = Catalog::new();
    catalog.add_product(1, "Product", 50.00);

    let mut cart = Cart::new();
    {
        let product = catalog.find_product(1).unwrap();
        cart.add_item(product);
    } // product reference ends here, but catalog still exists

    assert_eq!(cart.calculate_total(), 50.00); // Still works!
}

// === Source Code Pattern Tests ===

#[test]
fn test_cart_has_lifetime_parameter() {
    let source_code = get_cart_source();
    assert!(
        source_code.contains("Cart<'a>") || source_code.contains("Cart <'a>"),
        "Cart struct should have lifetime parameter <'a>"
    );
    assert!(
        source_code.contains("impl<'a>") || source_code.contains("impl <'a>"),
        "Cart impl should declare lifetime parameter <'a>"
    );
}

#[test]
fn test_cart_has_vec_of_references() {
    let source_code = get_cart_source();
    assert!(
        source_code.contains("Vec<&'a Product>") || source_code.contains("Vec <&'a Product>"),
        "Cart should store Vec<&'a Product> (vector of references with lifetime 'a)"
    );
}

#[test]
fn test_catalog_owns_products() {
    let source_code = get_catalog_source();
    assert!(
        source_code.contains("products: Vec<Product>") || source_code.contains("products : Vec<Product>"),
        "Catalog should own products with Vec<Product> (not references)"
    );
    assert!(
        !source_code.contains("Catalog<'a>"),
        "Catalog should NOT have a lifetime parameter (it owns the data)"
    );
}

fn get_cart_source() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution_cart.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../cart.rs")
    }
}

fn get_catalog_source() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution_catalog.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../catalog.rs")
    }
}
