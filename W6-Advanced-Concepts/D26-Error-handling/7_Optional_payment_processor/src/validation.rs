/* ========================================================== */
/*           🦀 VALIDATION LOGIC 🦀                          */
/* ========================================================== */

use crate::errors::ValidationError;
use crate::payment::{Card, Transaction};

// TODO: return Err(ValidationError::InvalidAmount) if amount is not positive
pub fn validate_amount(_amount: f64) -> Result<(), ValidationError> {
    Ok(())
}

// TODO: return Err(ValidationError::InvalidCardNumber) if card number is not exactly 16 digits
pub fn validate_card_number(_number: &str) -> Result<(), ValidationError> {
    Ok(())
}

// TODO: return Err(ValidationError::InvalidExpiry) if month is not between 1 and 12
pub fn validate_expiry(_month: u8) -> Result<(), ValidationError> {
    Ok(())
}

// TODO: call the three validate_* functions above using ? to propagate errors
pub fn validate_card(_card: &Card) -> Result<(), ValidationError> {
    Ok(())
}

// TODO: validate both the transaction amount and its card
pub fn validate_transaction(_transaction: &Transaction) -> Result<(), ValidationError> {
    Ok(())
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// validate_amount / validate_card_number / validate_expiry:
//   - Think about what condition makes each invalid, then return the matching ValidationError
//   - Look up: str::len, str::chars, char::is_ascii_digit
//
// validate_card / validate_transaction:
//   - Compose the smaller validators using the ? operator
//   - Look up: ? operator, error propagation in Rust
