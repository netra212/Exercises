use std::collections::HashMap;

// --- Destination Data ---

pub struct Destination {
    pub name: String,
    pub cost: i32,
}

impl Destination {
    pub fn new(name: &str, cost: i32) -> Self {
        Self {
            name: name.to_string(),
            cost,
        }
    }

    // TODO: Implement get_destinations() function
    // Look up HashMap in Rust documentation
    // Should return HashMap<&'static str, i32> with destinations and costs:
    // - paris: 250, rome: 300, barcelona: 220, amsterdam: 180, berlin: 200
    pub fn get_destinations() -> HashMap<&'static str, i32> {
        let mut m = HashMap::new();
        m.insert("PLACEHOLDER", 0);
        m
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::get_destinations()
            .get(name)
            .map(|&cost| Self::new(name, cost))
    }

    pub fn display_name(&self) -> String {
        Self::capitalize(&self.name)
    }

    pub fn to_string(&self) -> String {
        format!("{}: {}€", self.display_name(), self.cost)
    }

    // --- Destination Logic ---

    // TODO: Implement is_available() function
    // Look up HashMap contains_key method in Rust documentation
    // Should check if destination exists in get_destinations()
    pub fn is_available(_destination: &str) -> bool {
        false
    }

    // TODO: Implement all_to_string() function
    // Look up iterators, map, and join in Rust documentation
    // Should format all destinations as "- Name: Cost€" separated by newlines
    pub fn all_to_string() -> String {
        String::new()
    }

    // TODO: Implement capitalize() function
    // Look up string methods and character manipulation in Rust documentation
    // Should capitalize the first letter of a string
    pub fn capitalize(s: &str) -> String {
        s.to_string()
    }
}
