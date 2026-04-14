use crate::product::Product;

// The Catalog OWNS its products (no lifetime parameter needed)
pub struct Catalog {
    products: Vec<Product>,
}

impl Catalog {
    // TODO: Return a new empty Catalog
    pub fn new() -> Self {
        todo!()
    }

    // TODO: Create a Product and add it to the catalog
    pub fn add_product(&mut self, id: u32, name: &str, price: f64) {
    }

    // TODO: Find a product by id and return a reference to it, or None
    pub fn find_product(&self, id: u32) -> Option<&Product> {
        None
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// new():
//   - Catalog { products: Vec::new() }
//
// add_product():
//   - self.products.push(Product::new(id, name, price))
//   - Look up: push(), creating structs
//
// find_product():
//   - self.products.iter().find(|p| p.id == id)
//   - Look up: find(), iter(), returning Option<&T>
//   - Key concept: why doesn't Catalog need a lifetime param? It OWNS the products.
