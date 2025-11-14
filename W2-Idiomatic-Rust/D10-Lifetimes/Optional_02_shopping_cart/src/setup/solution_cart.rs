// * 🧪 RUSTFLAGS="--cfg solution_exists" cargo test --features solution

use super::solution_product::Product;

// TODO 1: Implement Cart with lifetime parameter
// The cart will store REFERENCES to products, not owned products
// The struct is already defined with lifetime parameter <'a>
// Your task is to implement the methods below
// Research: Why do we need a lifetime parameter here but not in Catalog?
pub struct Cart<'a> {
    items: Vec<&'a Product>,
}

impl<'a> Cart<'a> {
    // TODO 2: Implement new() constructor
    // This should return a new Cart with an empty Vec
    pub fn new() -> Self {
        Cart { items: Vec::new() }
    }

    // TODO 3: Implement add_item() method
    // This should:
    //   - Take &mut self and product: &'a Product
    //   - Add the product reference to the items vector
    // The &'a Product parameter means the product must live as long as 'a
    // This is what prevents the cart from outliving the catalog!
    pub fn add_item(&mut self, product: &'a Product) {
        self.items.push(product);
    }

    // TODO 4: Implement calculate_total() method
    // This should:
    //   - Take &self
    //   - Sum up the prices of all products in the cart
    //   - Return f64
    pub fn calculate_total(&self) -> f64 {
        self.items.iter().map(|p| p.price).sum()
    }
}
