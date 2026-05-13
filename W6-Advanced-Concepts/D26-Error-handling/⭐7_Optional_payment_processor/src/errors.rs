/* ========================================================== */
/*              🦀 CUSTOM ERROR TYPES 🦀                      */
/* ========================================================== */

use std::fmt;

// TODO 1: Define PaymentError enum with the following variants:
// - InsufficientFunds { required: f64, available: f64 }
// - InvalidCard
// - CardExpired
// - ProcessingFailed(String) - holds an error message
// Look up enum variants with named fields and data in Rust documentation
#[derive(Debug, PartialEq)]
pub enum PaymentError {
    InsufficientFunds { required: f64, available: f64 },
    InvalidCard,
    CardExpired,
    ProcessingFailed(String),
}

// TODO 2: Define ValidationError enum with the following variants:
// - InvalidAmount
// - InvalidCardNumber
// - InvalidExpiry
// - MissingField(String) - holds the field name
#[derive(Debug, PartialEq)]
pub enum ValidationError {
    InvalidAmount,
    InvalidCardNumber,
    InvalidExpiry,
    MissingField(String),
}

// TODO 3: Define ProcessorError enum that can wrap both error types:
// - Payment(PaymentError)
// - Validation(ValidationError)
// This demonstrates error composition
#[derive(Debug, PartialEq)]
pub enum ProcessorError {
    Payment(PaymentError),
    Validation(ValidationError),
}

impl fmt::Display for PaymentError {
    // TODO 4: Implement Display trait for PaymentError
    // Return descriptive messages for each variant
    // For InsufficientFunds, include the amounts
    // Look up Display trait and formatted strings in Rust documentation
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PaymentError::InsufficientFunds { required, available } => {
                write!(f, "Insufficient funds: required ${}, available ${}", required, available)
            }
            PaymentError::InvalidCard => write!(f, ""), // TODO: Add message
            PaymentError::CardExpired => write!(f, ""), // TODO: Add message
            PaymentError::ProcessingFailed(_msg) => write!(f, ""), // TODO: Include message
        }
    }
}

impl fmt::Display for ValidationError {
    // TODO 5: Implement Display trait for ValidationError
    // Return descriptive messages for each variant
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ValidationError::InvalidAmount => write!(f, "Invalid payment amount"),
            ValidationError::InvalidCardNumber => write!(f, ""), // TODO: Add message
            ValidationError::InvalidExpiry => write!(f, ""), // TODO: Add message
            ValidationError::MissingField(_field) => write!(f, ""), // TODO: Include field name
        }
    }
}

impl fmt::Display for ProcessorError {
    // TODO 6: Implement Display trait for ProcessorError
    // Delegate to the inner error's Display implementation
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ProcessorError::Payment(_err) => write!(f, ""), // TODO: Display payment error
            ProcessorError::Validation(_err) => write!(f, ""), // TODO: Display validation error
        }
    }
}

// TODO 7: Implement From trait to convert PaymentError into ProcessorError
// This allows using ? operator to propagate errors automatically
// Look up From trait and error conversion in Rust documentation

// TODO 8: Implement From trait to convert ValidationError into ProcessorError
