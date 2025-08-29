+++
title = "Bank Account Display Trait"
description = "Implementing Display trait for financial data structures"
+++


## Background & Objectives

This exercise demonstrates implementing the Display trait for financial data structures like bank accounts, showing professional formatting practices.

## Specs

Complete the TODOs in `src/bank/bank_account.rs` to implement a bank account system:

1. Define a BankAccount struct with name, iban, balance, and transactions fields
2. Check if initial_deposit is less than MIN_DEPOSIT and return error if so
3. Create a new account with proper initialization
4. Implement withdraw() to add negative transaction and return formatted string
5. Implement deposit() to add positive transaction and return formatted string
6. Convert all transactions to strings and join with newlines for history
7. Return a masked IBAN string for privacy
8. Return references to name and balance fields
9. Create new transactions and update balance
10. Implement Display trait for BankAccount with proper formatting

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Implementing Display trait for financial data
- Professional formatting of monetary values
- Error handling with Result type
- Iterator methods and collecting results
- String slicing and masking for privacy