/* ========================================================== */
/*              🦀 CUSTOM ERROR TYPES 🦀                      */
/* ========================================================== */

use std::fmt;

// TODO: define PaymentError enum with InsufficientFunds, InvalidCard, CardExpired, ProcessingFailed variants
#[derive(Debug, PartialEq)]
pub enum PaymentError {
    InsufficientFunds { required: f64, available: f64 },
    InvalidCard,
    CardExpired,
    ProcessingFailed(String),
}

// TODO: define ValidationError enum with InvalidAmount, InvalidCardNumber, InvalidExpiry, MissingField variants
#[derive(Debug, PartialEq)]
pub enum ValidationError {
    InvalidAmount,
    InvalidCardNumber,
    InvalidExpiry,
    MissingField(String),
}

// TODO: define ProcessorError enum that wraps PaymentError and ValidationError as variants
#[derive(Debug, PartialEq)]
pub enum ProcessorError {
    Payment(PaymentError),
    Validation(ValidationError),
}

impl fmt::Display for PaymentError {
    // TODO: return a descriptive message for each variant, including amounts for InsufficientFunds
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PaymentError::InsufficientFunds { required, available } => {
                write!(f, "Insufficient funds: required ${}, available ${}", required, available)
            }
            PaymentError::InvalidCard => write!(f, ""),
            PaymentError::CardExpired => write!(f, ""),
            PaymentError::ProcessingFailed(_msg) => write!(f, ""),
        }
    }
}

impl fmt::Display for ValidationError {
    // TODO: return a descriptive message for each variant
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ValidationError::InvalidAmount => write!(f, "Invalid payment amount"),
            ValidationError::InvalidCardNumber => write!(f, ""),
            ValidationError::InvalidExpiry => write!(f, ""),
            ValidationError::MissingField(_field) => write!(f, ""),
        }
    }
}

impl fmt::Display for ProcessorError {
    // TODO: delegate to the inner error's Display implementation
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ProcessorError::Payment(_err) => write!(f, ""),
            ProcessorError::Validation(_err) => write!(f, ""),
        }
    }
}

// TODO: implement From<PaymentError> for ProcessorError to enable ? propagation

// TODO: implement From<ValidationError> for ProcessorError to enable ? propagation

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// Display impls:
//   - Each empty write! should forward the variant's data as a readable sentence
//   - Look up: fmt::Display, write! with format arguments
//
// From trait:
//   - Think about wrapping the inner error in the matching ProcessorError variant
//   - Look up: From trait, impl From<X> for Y — this is what ? uses under the hood
