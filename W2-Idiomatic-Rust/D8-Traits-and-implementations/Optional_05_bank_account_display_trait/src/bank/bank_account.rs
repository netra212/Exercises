use std::fmt;

use crate::bank::deposit_error::DepositError;
use crate::bank::transaction::Transaction;


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

// TODO: Define a BankAccount struct with fields:
// - name: String
// - iban: String
// - balance: i32
// - transactions: Vec<Transaction>
// Research: Structs with multiple field types
pub struct BankAccount {
    name: String,
    iban: String,
    balance: i32,
    transactions: Vec<Transaction>,
}

impl BankAccount {
    const MIN_DEPOSIT: i32 = 100;

    pub fn new(name: &str, iban: &str, initial_deposit: i32) -> Result<Self, DepositError> {
        // TODO: Check if initial_deposit is less than MIN_DEPOSIT
        // If so, return Err(DepositError)
        // Research: Error handling with Result type
        if initial_deposit < Self::MIN_DEPOSIT {
            return Err(DepositError);
        }

        // TODO: Create a new account with:
        // - name and iban converted to String
        // - balance set to 0
        // - empty transactions Vec
        // Then add the initial transaction and return Ok(account)
        let mut account = Self {
            name: name.to_string(),
            iban: iban.to_string(),
            balance: 0,
            transactions: Vec::new(),
        };
        account.add_transaction(initial_deposit);

        Ok(account)
    }

    pub fn withdraw(&mut self, amount: i32) -> String {
        // TODO: Add a negative transaction (-amount)
        // Return formatted string: "Withdrawal of {amount}€ accepted. New balance: {balance}€."
        // Research: Formatting strings with variables
        self.add_transaction(-amount);
        format!("Withdrawal of {}€ accepted. New balance: {}€.", amount, self.balance)
    }

    pub fn deposit(&mut self, amount: i32) -> String {
        // TODO: Add a positive transaction (amount)
        // Return formatted string: "Deposit of {amount}€ accepted. New balance: {balance}€."
        self.add_transaction(amount);
        format!("Deposit of {}€ accepted. New balance: {}€.", amount, self.balance)
    }

    pub fn transactions_history(&self) -> String {
        // TODO: Convert all transactions to strings and join with newlines
        // Use iter(), map(), collect(), and join()
        // Research: Iterator methods and collecting results
        self.transactions
            .iter()
            .map(|t| t.to_string())
            .collect::<Vec<String>>()
            .join("\n")
    }

    pub fn get_iban(&self) -> String {
        // TODO: Return a masked IBAN string
        // If length > 10:
        //   Show first 4 chars, mask middle with *, show last 3 chars
        //   Format: "IBAN: {first4}{stars}{last3}"
        // Otherwise: "IBAN: {full_iban}"
        // Research: String slicing and formatting
        if self.iban.len() > 10 {
            let first4 = &self.iban[..4];
            let last3 = &self.iban[self.iban.len() - 3..];
            let stars = "*".repeat(self.iban.len() - 7);
            format!("IBAN: {}{}{}", first4, stars, last3)
        } else {
            format!("IBAN: {}", self.iban)
        }
    }

    pub fn name(&self) -> &str {
        // TODO: Return a reference to the name field
        &self.name
    }

    pub fn balance(&self) -> i32 {
        // TODO: Return the current balance
        self.balance
    }

    fn add_transaction(&mut self, amount: i32) {
        // TODO: Create a new Transaction and push it to transactions
        // Update balance by adding the amount
        // Research: Pushing to vectors and updating fields
        self.transactions.push(Transaction::new(amount));
        self.balance += amount;
    }
}

// TODO: Implement Display trait for BankAccount
// Format should be:
// "Account Owner: {name}\n{iban}\nBalance: {balance}"
// Use get_iban() for the IBAN field
// Research: fmt::Display trait and write! macro
#[cfg(not(all(feature = "solution", solution_exists)))]
impl fmt::Display for BankAccount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Account Owner: {}\n{}\nBalance: {}€",
            self.name(),
            self.get_iban(),
            self.balance()
        )
    }
}
