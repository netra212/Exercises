// TODO: Define Transaction struct with the following fields:
// - Product name (String)
// - Product category (String)
// - Transaction amount (f64)
// - Customer name (String)
// Look up struct definition in Rust documentation
#[derive(Debug, Clone)]
pub struct Transaction {
    pub product: String,
    // TODO: Add 3 more fields here
}

impl Transaction {
    // TODO: Implement new() function to create a new Transaction
    // Look up struct initialization in Rust documentation
    pub fn new(_product: &str, _category: &str, _amount: f64, _customer: &str) -> Self {
        Self {
            product: String::new(),
            // Initialize other fields here
        }
    }

    pub fn get_product(&self) -> &str {
        &self.product
    }

    pub fn get_category(&self) -> &str {
        // TODO: Return reference to category
        ""
    }

    pub fn get_amount(&self) -> f64 {
        // TODO: Return amount value
        0.0
    }

    pub fn get_customer(&self) -> &str {
        // TODO: Return reference to customer
        ""
    }
}
