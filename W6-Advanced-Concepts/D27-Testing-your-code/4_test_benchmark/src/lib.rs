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

// TODO: filter customers with total_spent > 1000.0 using Vec::new() and push
pub fn filter_customers_push(_customers: &[Customer]) -> Vec<Customer> {
    Vec::new()
}

// TODO: same filter but pre-allocate with Vec::with_capacity (estimate ~30% premium)
pub fn filter_customers_with_capacity(_customers: &[Customer]) -> Vec<Customer> {
    Vec::new()
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// filter_customers_push:
//   - Iterate over customers, check total_spent, push a clone into the result vec
//   - Look up: Vec::new, Vec::push, for loop, Clone
//
// filter_customers_with_capacity:
//   - Think about why pre-allocating can reduce allocations — same logic, different constructor
//   - Look up: Vec::with_capacity
