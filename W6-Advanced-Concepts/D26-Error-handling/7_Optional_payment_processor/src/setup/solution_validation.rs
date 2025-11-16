/* ========================================================== */
/*        🦀 SOLUTION: VALIDATION LOGIC 🦀                   */
/* ========================================================== */

use super::solution_errors::ValidationError;
use super::solution_payment::{Card, Transaction};

pub fn validate_amount(amount: f64) -> Result<(), ValidationError> {
    if amount <= 0.0 {
        return Err(ValidationError::InvalidAmount);
    }
    Ok(())
}

pub fn validate_card_number(number: &str) -> Result<(), ValidationError> {
    if number.len() != 16 || !number.chars().all(|c| c.is_ascii_digit()) {
        return Err(ValidationError::InvalidCardNumber);
    }
    Ok(())
}

pub fn validate_expiry(month: u8) -> Result<(), ValidationError> {
    if !(1..=12).contains(&month) {
        return Err(ValidationError::InvalidExpiry);
    }
    Ok(())
}

pub fn validate_card(card: &Card) -> Result<(), ValidationError> {
    validate_card_number(&card.number)?;
    validate_expiry(card.expiry_month)?;
    Ok(())
}

pub fn validate_transaction(transaction: &Transaction) -> Result<(), ValidationError> {
    validate_amount(transaction.amount)?;
    validate_card(&transaction.card)?;
    Ok(())
}
