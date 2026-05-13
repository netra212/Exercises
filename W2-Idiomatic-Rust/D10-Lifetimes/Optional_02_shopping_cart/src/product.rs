#[derive(Debug, PartialEq)]
pub struct Product {
    pub id: u32,
    pub name: String,
    pub price: f64,
}

impl Product {
    // TODO: Create a new Product from id, name (&str), and price
    pub fn new(id: u32, name: &str, price: f64) -> Self {
        todo!()
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// new():
//   - Product { id, name: name.to_string(), price }
//   - Look up: struct initialization, to_string()
