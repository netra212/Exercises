#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

#[derive(Debug, Clone, PartialEq)]
pub struct Customer {
    pub id: u32,
    pub name: String,
    pub total_spent: f64,
}

// TODO 1: Implement filter_customers_push function
// - Create a function that takes customers: &[Customer] as parameter
// - Return a Vec<Customer> containing only premium customers (total_spent > 1000.0)
// - Use Vec::new() to create the result vector (without pre-allocation)
// - Use a loop to check each customer and push premium customers to the result
// Research: Vec::new(), push(), filtering patterns
pub fn filter_customers_push(_customers: &[Customer]) -> Vec<Customer> {
    Vec::new()
}

// TODO 2: Implement filter_customers_with_capacity function
// - Create a function that takes customers: &[Customer] as parameter
// - Return a Vec<Customer> containing only premium customers (total_spent > 1000.0)
// - Estimate capacity: assume ~30% of customers are premium (customers.len() / 3)
// - Use Vec::with_capacity() to pre-allocate estimated space
// - Use a loop to check each customer and push premium customers to the result
// Research: Vec::with_capacity(), capacity estimation strategies
pub fn filter_customers_with_capacity(_customers: &[Customer]) -> Vec<Customer> {
    Vec::new()
}
