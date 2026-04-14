use std::cmp::Ordering;

// TODO: Derive Debug and Eq for LateExcuse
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
        Self {
            text: text.to_string(),
            creativity,
            believability,
            reuse_count,
        }
    }

    pub fn effectiveness(&self) -> u32 {
        // TODO: Formula: (creativity * 5) + (believability * 10) - (reuse_count / 20)
        (self.creativity * 5) + (self.believability * 10) - (self.reuse_count / 20)
    }

    pub fn text(&self) -> &str {
        // TODO: Return a reference to the text field
        &self.text
    }
}

// TODO: Implement Ord — compare based on effectiveness()
#[cfg(not(all(feature = "solution", solution_exists)))]
impl Ord for LateExcuse {
    fn cmp(&self, other: &Self) -> Ordering {
        Ordering::Equal
    }
}

// TODO: Implement PartialOrd — delegate to cmp() with Some(self.cmp(other))
#[cfg(not(all(feature = "solution", solution_exists)))]
impl PartialOrd for LateExcuse {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        None
    }
}

// TODO: Implement PartialEq — compare effectiveness() values
#[cfg(not(all(feature = "solution", solution_exists)))]
impl PartialEq for LateExcuse {
    fn eq(&self, other: &Self) -> bool {
        false
    }
}

// TODO: Implement Eq (marker trait, no methods needed)
#[cfg(not(all(feature = "solution", solution_exists)))]
impl Eq for LateExcuse {}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// Derive Eq:
//   - Add Eq to the #[derive(...)] list; but since you're implementing PartialEq manually
//     you cannot derive Eq at the same time — use impl Eq for LateExcuse {} instead
//   - Look up: Eq marker trait, derive vs manual impl
//
// Ord::cmp:
//   - Compare self.effectiveness().cmp(&other.effectiveness())
//   - Look up: Ordering, u32::cmp()
//
// PartialOrd::partial_cmp:
//   - Return Some(self.cmp(other)) to delegate to your Ord impl
//   - Look up: PartialOrd, delegating to Ord
//
// PartialEq::eq:
//   - Return self.effectiveness() == other.effectiveness()
//   - Look up: PartialEq, == operator
