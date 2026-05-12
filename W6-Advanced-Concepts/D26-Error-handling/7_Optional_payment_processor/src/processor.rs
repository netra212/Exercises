/* ========================================================== */
/*           🦀 PAYMENT PROCESSOR 🦀                         */
/* ========================================================== */

use crate::errors::{PaymentError, ProcessorError};
use crate::payment::{Receipt, Transaction};
use crate::validation;

pub struct PaymentProcessor {
    pub account_balance: f64,
}

impl PaymentProcessor {
    pub fn new(balance: f64) -> Self {
        Self {
            account_balance: balance,
        }
    }

    // TODO: validate the transaction, check expiry, check funds, deduct, and return a Receipt
    pub fn process_payment(&mut self, _transaction: Transaction) -> Result<Receipt, ProcessorError> {
        Err(ProcessorError::Payment(PaymentError::ProcessingFailed(
            "Not implemented".to_string(),
        )))
    }

    // TODO: validate the amount is positive, then add it back to account_balance
    pub fn refund(&mut self, _amount: f64) -> Result<(), ProcessorError> {
        Ok(())
    }

    // TODO: call process_payment for each transaction, stopping and returning on the first error
    pub fn batch_process(
        &mut self,
        _transactions: Vec<Transaction>,
    ) -> Result<Vec<Receipt>, ProcessorError> {
        Ok(Vec::new())
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// process_payment:
//   - Use ? on validate_transaction — the From impl in errors.rs handles the conversion
//   - Check is_expired() and insufficient funds before mutating account_balance
//
// batch_process:
//   - A simple for loop with ? is enough — you don't need iterator magic here
