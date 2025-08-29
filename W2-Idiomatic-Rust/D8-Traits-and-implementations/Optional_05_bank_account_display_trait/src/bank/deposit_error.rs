use std::error::Error;
use std::fmt;
use std::fmt::Display;

#[derive(Debug)]
pub struct DepositError;

impl Display for DepositError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Insufficient deposit")
    }
}

impl Error for DepositError {}
