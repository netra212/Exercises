/* ========================================================== */
/*           🦀 PAYMENT STRUCTURES 🦀                        */
/* ========================================================== */

#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub number: String,
    pub expiry_month: u8,
    pub expiry_year: u16,
    pub cvv: String,
}

impl Card {
    pub fn new(number: &str, expiry_month: u8, expiry_year: u16, cvv: &str) -> Self {
        Self {
            number: number.to_string(),
            expiry_month,
            expiry_year,
            cvv: cvv.to_string(),
        }
    }

    // TODO 1: Implement is_expired() method
    // Check if the card is expired based on current date
    // For simplicity, use year 2025 and month 11 as "current date"
    // Look up comparison operators in Rust documentation
    pub fn is_expired(&self) -> bool {
        false // TODO: Implement expiry check
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Transaction {
    pub amount: f64,
    pub card: Card,
    pub description: String,
}

impl Transaction {
    pub fn new(amount: f64, card: Card, description: &str) -> Self {
        Self {
            amount,
            card,
            description: description.to_string(),
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Receipt {
    pub transaction_id: String,
    pub amount: f64,
    pub status: String,
}

impl Receipt {
    pub fn new(transaction_id: &str, amount: f64, status: &str) -> Self {
        Self {
            transaction_id: transaction_id.to_string(),
            amount,
            status: status.to_string(),
        }
    }
}
