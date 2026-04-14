/* ========================================================== */
/*        🦀 SOLUTION: PAYMENT PROCESSOR 🦀                  */
/* ========================================================== */

use super::solution_errors::{PaymentError, ProcessorError};
use super::solution_payment::{Receipt, Transaction};
use super::solution_validation;

pub struct PaymentProcessor {
    pub account_balance: f64,
}

impl PaymentProcessor {
    pub fn new(balance: f64) -> Self {
        Self {
            account_balance: balance,
        }
    }

    pub fn process_payment(&mut self, transaction: Transaction) -> Result<Receipt, ProcessorError> {
        // Validate transaction
        solution_validation::validate_transaction(&transaction)?;

        // Check if card is expired
        if transaction.card.is_expired() {
            return Err(PaymentError::CardExpired.into());
        }

        // Check sufficient funds
        if self.account_balance < transaction.amount {
            return Err(PaymentError::InsufficientFunds {
                required: transaction.amount,
                available: self.account_balance,
            }
            .into());
        }

        // Process payment
        self.account_balance -= transaction.amount;

        // Generate receipt
        let receipt = Receipt::new(
            &format!("TXN-{}", rand_id()),
            transaction.amount,
            "SUCCESS",
        );

        Ok(receipt)
    }

    pub fn refund(&mut self, amount: f64) -> Result<(), ProcessorError> {
        solution_validation::validate_amount(amount)?;
        self.account_balance += amount;
        Ok(())
    }

    pub fn batch_process(
        &mut self,
        transactions: Vec<Transaction>,
    ) -> Result<Vec<Receipt>, ProcessorError> {
        let mut receipts = Vec::new();

        for transaction in transactions {
            let receipt = self.process_payment(transaction)?;
            receipts.push(receipt);
        }

        Ok(receipts)
    }
}

fn rand_id() -> u32 {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hash, Hasher};

    let random_state = RandomState::new();
    let mut hasher = random_state.build_hasher();
    std::time::SystemTime::now().hash(&mut hasher);
    (hasher.finish() % 100000) as u32
}
