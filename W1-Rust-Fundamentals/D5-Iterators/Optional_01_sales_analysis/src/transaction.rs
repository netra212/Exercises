#[derive(Debug, Clone)]
pub struct Transaction {
    pub product: String,
    // TODO: Add category (String), amount (f64), and customer (String) fields
}

impl Transaction {
    // TODO: Implement new() to initialize all four fields from the parameters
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// Struct fields:
//   - Add category: String, amount: f64, customer: String alongside product
//
// new():
//   - Convert &str params to String with .to_string()
//   - Look up: struct initialization, to_string()
//
// Getters:
//   - Return &self.field_name for Strings, self.field_name for f64
