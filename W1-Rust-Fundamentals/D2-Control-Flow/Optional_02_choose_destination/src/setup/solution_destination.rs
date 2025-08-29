// * 🧪 RUSTFLAGS="--cfg solution_exists" cargo test --features solution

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

    pub fn get_destinations() -> HashMap<&'static str, i32> {
        let mut m = HashMap::new();
        m.insert("paris", 250);
        m.insert("rome", 300);
        m.insert("barcelona", 220);
        m.insert("amsterdam", 180);
        m.insert("berlin", 200);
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
    pub fn is_available(destination: &str) -> bool {
        Self::get_destinations().contains_key(destination)
    }

    pub fn all_to_string() -> String {
        Self::get_destinations()
            .iter()
            .map(|(destination, cost)| format!("- {}: {}€", Self::capitalize(destination), cost))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn capitalize(s: &str) -> String {
        let mut c = s.chars();
        match c.next() {
            None => String::new(),
            Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        }
    }
}
