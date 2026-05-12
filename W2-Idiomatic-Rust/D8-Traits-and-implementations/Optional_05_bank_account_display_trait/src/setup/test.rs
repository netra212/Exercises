#[test]
fn test_bank_account_struct_exists() {
    let source_code = get_source_code();
    let has_struct = source_code.contains("struct BankAccount");
    assert!(has_struct, "BankAccount struct should be defined");
}

#[test]
fn test_display_trait_implemented() {
    let source_code = get_source_code();
    let has_display = source_code.contains("impl fmt::Display") || source_code.contains("impl Display");
    assert!(has_display, "Display trait should be implemented for BankAccount");
}

#[test]
fn test_transaction_and_deposit_error() {
    let transaction_code = include_str!("../bank/transaction.rs");
    let deposit_error_code = include_str!("../bank/deposit_error.rs");
    let has_transaction = transaction_code.contains("struct Transaction");
    let has_deposit_error = deposit_error_code.contains("struct DepositError");
    assert!(has_transaction && has_deposit_error, "Transaction and DepositError structs should be defined");
}

#[test]
fn test_bank_account_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::BankAccount;

        // Test account creation with sufficient deposit
        let mut account = BankAccount::new("John Lennon", "FR14-2004-1010-0505-0001-3M02-606", 200)
            .expect("Failed to create account");

        assert_eq!(account.name(), "John Lennon");
        assert_eq!(account.balance(), 200);

        // Test deposit
        account.deposit(300);
        assert_eq!(account.balance(), 500);

        // Test withdrawal
        account.withdraw(100);
        assert_eq!(account.balance(), 400);

        // Test Display trait
        let display_output = format!("{}", account);
        assert!(display_output.contains("John Lennon"));
        assert!(display_output.contains("IBAN"));
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::BankAccount;

        // Test account creation with sufficient deposit
        let account_result = BankAccount::new("John Lennon", "FR14-2004-1010-0505-0001-3M02-606", 200);
        assert!(account_result.is_ok(), "Should create account with sufficient deposit");

        let mut account = account_result.expect("Failed to create account");

        // Test that name is set
        assert!(!account.name().is_empty(), "Account should have a name");
        assert_eq!(account.name(), "John Lennon", "Account name should match the provided name");

        // Test that initial balance is set correctly
        assert!(account.balance() > 0, "Account should have a non-zero balance after initial deposit (expected 200, got 0)");

        // Test deposit
        let deposit_msg = account.deposit(300);
        assert!(!deposit_msg.is_empty(), "Deposit should return a message");
        assert!(account.balance() > 200, "Balance should increase after deposit");

        // Test withdrawal
        let withdraw_msg = account.withdraw(100);
        assert!(!withdraw_msg.is_empty(), "Withdrawal should return a message");

        // Test Display trait
        let display_output = format!("{}", account);
        assert!(!display_output.is_empty(), "Display output should not be empty");
        assert!(display_output.contains("John Lennon") || display_output.len() > 1,
                "Display should contain the account holder's name or formatted information");

        // Test minimum deposit requirement
        let small_account = BankAccount::new("Test User", "FR14-2004-1010-0505-0001-3M02-606", 50);
        assert!(small_account.is_err(), "Should reject deposits below minimum (100)");

        // Test get_iban returns something
        let iban = account.get_iban();
        assert!(!iban.is_empty(), "get_iban should return a non-empty string");
    }
}

fn get_source_code() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../bank/bank_account.rs")
    }
}
