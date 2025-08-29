use std::collections::HashMap;

// TODO: Define Itinerary struct
// Look up structs in Rust documentation
// Should have a field called destinations of type Vec<String>
pub struct Itinerary {
    destinations: Vec<String>,
}

impl Itinerary {
    pub fn new() -> Self {
        Self {
            destinations: Vec::new(),
        }
    }

    // TODO: Implement add_destination() method
    // Look up Vec push method in Rust documentation
    // Should add destination string to the destinations vector
    pub fn add_destination(&mut self, _destination: &str) {
        // Implementation needed
    }

    // TODO: Implement to_string() method
    // Look up Vec join method in Rust documentation
    // Should join destinations with " → " separator
    pub fn to_string(&self) -> String {
        String::new()
    }

    // TODO: Implement total_cost() method
    // Look up for loops and HashMap get in Rust documentation
    // Should calculate total cost by summing up costs from destinations_map
    pub fn total_cost(&self, _destinations_map: &HashMap<&str, i32>) -> i32 {
        0
    }

    // TODO: Implement is_empty() method
    // Look up Vec is_empty method in Rust documentation
    // Should return true if destinations vector is empty
    pub fn is_empty(&self) -> bool {
        true
    }

    pub fn get_destinations(&self) -> &Vec<String> {
        &self.destinations
    }
}
