/* ========================================================== */
/*           🦀 VALIDATION LOGIC 🦀                          */
/* ========================================================== */

use crate::errors::ValidationError;
use crate::payment::{Card, Transaction};

// TODO 1: Implement validate_amount() function
// Validate that amount is positive and not zero
// Return Result<(), ValidationError>
// Look up Result type and error handling in Rust documentation
pub fn validate_amount(_amount: f64) -> Result<(), ValidationError> {
    Ok(()) // TODO: Implement validation
}

// TODO 2: Implement validate_card_number() function
// Validate that card number is exactly 16 digits
// Return Result<(), ValidationError>
// Look up string methods and character checking in Rust documentation
pub fn validate_card_number(_number: &str) -> Result<(), ValidationError> {
    Ok(()) // TODO: Implement validation
}

// TODO 3: Implement validate_expiry() function
// Validate that expiry_month is between 1 and 12
// Return Result<(), ValidationError>
pub fn validate_expiry(_month: u8) -> Result<(), ValidationError> {
    Ok(()) // TODO: Implement validation
}

// TODO 4: Implement validate_card() function
// Validate all card fields by calling the above functions
// Use ? operator to propagate errors
// Return Result<(), ValidationError>
// Look up ? operator and error propagation in Rust documentation
pub fn validate_card(_card: &Card) -> Result<(), ValidationError> {
    Ok(()) // TODO: Implement full card validation
}

// TODO 5: Implement validate_transaction() function
// Validate both the amount and the card
// Return Result<(), ValidationError>
pub fn validate_transaction(_transaction: &Transaction) -> Result<(), ValidationError> {
    Ok(()) // TODO: Implement transaction validation
}
