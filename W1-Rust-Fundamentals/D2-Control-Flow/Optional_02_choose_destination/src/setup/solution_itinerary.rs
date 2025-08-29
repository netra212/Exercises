// * 🧪 RUSTFLAGS="--cfg solution_exists" cargo test --features solution

use std::collections::HashMap;

pub struct Itinerary {
    destinations: Vec<String>,
}

impl Itinerary {
    pub fn new() -> Self {
        Self {
            destinations: Vec::new(),
        }
    }

    pub fn add_destination(&mut self, destination: &str) {
        self.destinations.push(destination.to_string());
    }

    pub fn to_string(&self) -> String {
        self.destinations.join(" → ")
    }

    pub fn total_cost(&self, destinations_map: &HashMap<&str, i32>) -> i32 {
        let mut total = 0;
        for destination in &self.destinations {
            if let Some(cost) = destinations_map.get(destination.as_str()) {
                total += cost;
            }
        }
        total
    }

    pub fn is_empty(&self) -> bool {
        self.destinations.is_empty()
    }

    pub fn get_destinations(&self) -> &Vec<String> {
        &self.destinations
    }
}
