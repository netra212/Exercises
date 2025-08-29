mod setup;

mod bank;

use crate::bank::bank_account::BankAccount;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


fn main() {
    // Create account
    let mut account = BankAccount::new("John Lennon", "FR14-2004-1010-0505-0001-3M02-606", 200)
        .expect("Failed to create account");

    println!("{}", account);

    // Example of using the account
    println!("\nMaking a deposit of 300€...");
    println!("{}", account.deposit(300));

    // Check if balance is sufficient before withdrawal
    let withdrawal_amount = 600;
    if account.balance() >= withdrawal_amount {
        println!("\nMaking a withdrawal of {}€...", withdrawal_amount);
        println!("{}", account.withdraw(withdrawal_amount));
    } else {
        println!(
            "\nInsufficient funds for withdrawal of {}€. Current balance: {}€",
            withdrawal_amount,
            account.balance()
        );
    }

    // Show transaction history
    println!("\nTransaction history:");
    println!("{}", account.transactions_history());
}
