use crate::product::Product;

// TODO 1: Implement Catalog methods
// The struct is already defined with products: Vec<Product>
// Your task is to implement the methods below
// Research: Why doesn't Catalog need a lifetime parameter?
// Answer: Because it OWNS the products, it doesn't borrow them!
pub struct Catalog {
    products: Vec<Product>,
}

impl Catalog {
    // TODO 2: Implement new() constructor
    // This should return a new Catalog with an empty Vec
    pub fn new() -> Self {
        // TODO: Create and return a Catalog
        todo!()
    }

    // TODO 3: Implement add_product() method
    // This should:
    //   - Take &mut self and parameters for id, name, price
    //   - Create a new Product using Product::new()
    //   - Add it to the products vector
    pub fn add_product(&mut self, id: u32, name: &str, price: f64) {
        // TODO: Create product and add to catalog
    }

    // TODO 4: Implement find_product() method
    // This should:
    //   - Take &self and id: u32
    //   - Return Option<&Product> (a reference to the product, or None)
    //   - Use iterator methods to search for product by id
    // Research: Why do we return &Product instead of Product?
    pub fn find_product(&self, id: u32) -> Option<&Product> {
        // TODO: Search for and return reference to product
        None
    }
}
