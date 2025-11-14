// * 🧪 RUSTFLAGS="--cfg solution_exists" cargo test --features solution

// TODO: Define Transaction struct with the following fields:
// - Product name (String)
// - Product category (String)
// - Transaction amount (f64)
// - Customer name (String)
// Look up struct definition in Rust documentation
#[derive(Debug, Clone)]
pub struct Transaction {
    pub product: String,
    pub category: String,
    pub amount: f64,
    pub customer: String,
}

impl Transaction {
    // TODO: Implement new() function to create a new Transaction
    // Look up struct initialization in Rust documentation
    pub fn new(product: &str, category: &str, amount: f64, customer: &str) -> Self {
        Self {
            product: product.to_string(),
            category: category.to_string(),
            amount,
            customer: customer.to_string(),
        }
    }

    pub fn get_product(&self) -> &str {
        &self.product
    }

    pub fn get_category(&self) -> &str {
        &self.category
    }

    pub fn get_amount(&self) -> f64 {
        self.amount
    }

    pub fn get_customer(&self) -> &str {
        &self.customer
    }
}
