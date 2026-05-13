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

    // TODO: Push the destination string into the destinations vector
    pub fn add_destination(&mut self, _destination: &str) {
        // Implementation needed
    }

    // TODO: Join the destinations with " → " and return the result
    pub fn to_string(&self) -> String {
        String::new()
    }

    // TODO: Sum costs for each destination using the provided map and return the total
    pub fn total_cost(&self, _destinations_map: &HashMap<&str, i32>) -> i32 {
        0
    }

    // TODO: Return whether the destinations vector has no elements
    pub fn is_empty(&self) -> bool {
        true
    }

    pub fn get_destinations(&self) -> &Vec<String> {
        &self.destinations
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// add_destination:
//   - Look up: Vec::push
//
// to_string:
//   - Look up: Vec::join, iterator methods
//
// total_cost:
//   - Iterate over self.destinations and look up each name in the map
//   - Look up: HashMap::get, for loops, accumulation pattern
//
// is_empty:
//   - Look up: Vec::is_empty
