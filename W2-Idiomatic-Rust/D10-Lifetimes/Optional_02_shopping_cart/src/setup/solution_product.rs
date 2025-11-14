// * 🧪 RUSTFLAGS="--cfg solution_exists" cargo test --features solution

// TODO 1: Implement Product methods
// The struct is already defined with three fields: id, name, price
// Your task is to implement the methods below
// Research: Why don't we need lifetime annotations for this struct?
#[derive(Debug, PartialEq)]
pub struct Product {
    pub id: u32,
    pub name: String,
    pub price: f64,
}

impl Product {
    // TODO 2: Implement the new() constructor
    // This should:
    //   - Take parameters: id: u32, name: &str, price: f64
    //   - Return a new Product instance
    //   - Convert &str to String using .to_string()
    pub fn new(id: u32, name: &str, price: f64) -> Self {
        Product {
            id,
            name: name.to_string(),
            price,
        }
    }
}
