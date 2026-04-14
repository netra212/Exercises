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

    // TODO: Return a HashMap with destinations and costs: paris=250, rome=300, barcelona=220, amsterdam=180, berlin=200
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

    // TODO: Return true if the destination key exists in get_destinations()
    pub fn is_available(_destination: &str) -> bool {
        false
    }

    // TODO: Format all destinations as "- Name: Cost€" lines joined by newlines
    pub fn all_to_string() -> String {
        String::new()
    }

    // TODO: Return the string with its first letter uppercased
    pub fn capitalize(s: &str) -> String {
        s.to_string()
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// get_destinations:
//   - Look up: HashMap::insert, HashMap literal patterns
//
// is_available:
//   - Look up: HashMap::contains_key
//
// all_to_string:
//   - Look up: Iterator::map, Iterator::collect, Vec::join
//
// capitalize:
//   - Split on the first character boundary, uppercase it, then concatenate the rest
//   - Look up: chars, to_uppercase, string slicing
