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

    // TODO 1: Implement process_payment() method
    // This is the main method that processes a payment transaction
    // Steps:
    // 1. Validate the transaction using validation::validate_transaction()
    // 2. Check if card is expired using card.is_expired()
    // 3. Check if account has sufficient funds
    // 4. Deduct amount from account_balance
    // 5. Return a Receipt with success status
    //
    // Use ? operator to propagate ValidationError (it will auto-convert to ProcessorError)
    // Return Result<Receipt, ProcessorError>
    // Look up error propagation and From trait in Rust documentation
    pub fn process_payment(&mut self, _transaction: Transaction) -> Result<Receipt, ProcessorError> {
        Err(ProcessorError::Payment(PaymentError::ProcessingFailed(
            "Not implemented".to_string(),
        )))
    }

    // TODO 2: Implement refund() method
    // Add the amount back to the account balance
    // Validate that amount is positive
    // Return Result<(), ProcessorError>
    pub fn refund(&mut self, _amount: f64) -> Result<(), ProcessorError> {
        Ok(()) // TODO: Implement refund
    }

    // TODO 3: Implement batch_process() method
    // Process multiple transactions
    // If any transaction fails, stop processing and return the error
    // Return Result<Vec<Receipt>, ProcessorError>
    // Look up collecting Results in Rust documentation
    pub fn batch_process(
        &mut self,
        _transactions: Vec<Transaction>,
    ) -> Result<Vec<Receipt>, ProcessorError> {
        Ok(Vec::new()) // TODO: Implement batch processing
    }
}
