use std::cmp::Ordering;

// TODO: Derive Debug and Eq for LateExcuse
// Research: Deriving standard traits in Rust
#[derive(Debug)]
pub struct LateExcuse {
    text: String,
    creativity: u32,    // Rated 1-10
    believability: u32, // Rated 1-10
    reuse_count: u32,   // How many times it's been used
}

impl LateExcuse {
    pub fn new(text: &str, creativity: u32, believability: u32, reuse_count: u32) -> Self {
        // TODO: Initialize all fields from parameters
        // Research: Converting &str to String
        Self {
            text: text.to_string(),
            creativity,
            believability,
            reuse_count,
        }
    }

    pub fn effectiveness(&self) -> u32 {
        // TODO: Calculate effectiveness:
        // Creativity is worth 5 points per unit
        // Believability is worth 10 points per unit
        // But each reuse reduces effectiveness (divide by 20)
        // Formula: (creativity * 5) + (believability * 10) - (reuse_count / 20)
        // Research: Basic arithmetic in Rust
        (self.creativity * 5) + (self.believability * 10) - (self.reuse_count / 20)
    }

    pub fn text(&self) -> &str {
        // TODO: Return a reference to the text field
        &self.text
    }
}

// TODO: Implement Ord trait to make LateExcuse fully orderable
// Compare based on effectiveness()
// Research: Ord trait and Ordering in Rust
#[cfg(not(all(feature = "solution", solution_exists)))]
impl Ord for LateExcuse {
    fn cmp(&self, other: &Self) -> Ordering {
        Ordering::Equal
    }
}

// TODO: Implement PartialOrd trait for partial ordering
// Use Some(self.cmp(other)) to delegate to Ord
// Research: PartialOrd vs Ord traits
#[cfg(not(all(feature = "solution", solution_exists)))]
impl PartialOrd for LateExcuse {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        None
    }
}

// TODO: Implement PartialEq trait for equality comparison
// Compare based on effectiveness()
// Research: PartialEq trait in Rust
#[cfg(not(all(feature = "solution", solution_exists)))]
impl PartialEq for LateExcuse {
    fn eq(&self, other: &Self) -> bool {
        false
    }
}

// TODO: Implement Eq trait (marker trait, no methods needed)
// Required for full equality semantics
// Research: Eq trait as a marker trait
#[cfg(not(all(feature = "solution", solution_exists)))]
impl Eq for LateExcuse {}
