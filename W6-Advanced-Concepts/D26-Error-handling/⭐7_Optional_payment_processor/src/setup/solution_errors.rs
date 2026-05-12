/* ========================================================== */
/*         🦀 SOLUTION: CUSTOM ERROR TYPES 🦀                */
/* ========================================================== */

use std::fmt;

#[derive(Debug, PartialEq)]
pub enum PaymentError {
    InsufficientFunds { required: f64, available: f64 },
    InvalidCard,
    CardExpired,
    ProcessingFailed(String),
}

#[derive(Debug, PartialEq)]
pub enum ValidationError {
    InvalidAmount,
    InvalidCardNumber,
    InvalidExpiry,
    MissingField(String),
}

#[derive(Debug, PartialEq)]
pub enum ProcessorError {
    Payment(PaymentError),
    Validation(ValidationError),
}

impl fmt::Display for PaymentError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PaymentError::InsufficientFunds { required, available } => {
                write!(
                    f,
                    "Insufficient funds: required ${}, available ${}",
                    required, available
                )
            }
            PaymentError::InvalidCard => write!(f, "Invalid card"),
            PaymentError::CardExpired => write!(f, "Card has expired"),
            PaymentError::ProcessingFailed(msg) => write!(f, "Processing failed: {}", msg),
        }
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ValidationError::InvalidAmount => write!(f, "Invalid payment amount"),
            ValidationError::InvalidCardNumber => write!(f, "Invalid card number"),
            ValidationError::InvalidExpiry => write!(f, "Invalid expiry date"),
            ValidationError::MissingField(field) => write!(f, "Missing field: {}", field),
        }
    }
}

impl fmt::Display for ProcessorError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ProcessorError::Payment(err) => write!(f, "{}", err),
            ProcessorError::Validation(err) => write!(f, "{}", err),
        }
    }
}

impl From<PaymentError> for ProcessorError {
    fn from(err: PaymentError) -> Self {
        ProcessorError::Payment(err)
    }
}

impl From<ValidationError> for ProcessorError {
    fn from(err: ValidationError) -> Self {
        ProcessorError::Validation(err)
    }
}
