use crate::product::Product;

// Cart holds REFERENCES to products — hence the lifetime parameter <'a>
// This ensures the cart cannot outlive the catalog that owns the products
pub struct Cart<'a> {
    items: Vec<&'a Product>,
}

impl<'a> Cart<'a> {
    // TODO: Return a new empty Cart
    pub fn new() -> Self {
        todo!()
    }

    // TODO: Add a product reference to the cart
    pub fn add_item(&mut self, product: &'a Product) {
    }

    // TODO: Sum up and return the total price of all items
    pub fn calculate_total(&self) -> f64 {
        0.0
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// new():
//   - Cart { items: Vec::new() }
//
// add_item():
//   - self.items.push(product)
//   - Look up: why &'a Product? The reference must live as long as the Cart.
//
// calculate_total():
//   - self.items.iter().map(|p| p.price).sum()
//   - Look up: map(), sum(), accessing fields through references
//   - Key concept: why does Cart need 'a but Catalog doesn't?
