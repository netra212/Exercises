/* ========================================================== */
/*                    🦀 TESTS 🦀                            */
/* ========================================================== */

use super::solution_errors::*;
use super::solution_payment::*;
use super::solution_processor::*;
use super::solution_validation::*;

#[test]
fn test_payment_error_display() {
    let err = PaymentError::InsufficientFunds {
        required: 100.0,
        available: 50.0,
    };
    assert_eq!(
        format!("{}", err),
        "Insufficient funds: required $100, available $50"
    );

    let err = PaymentError::CardExpired;
    assert_eq!(format!("{}", err), "Card has expired");
}

#[test]
fn test_validation_error_display() {
    let err = ValidationError::InvalidAmount;
    assert_eq!(format!("{}", err), "Invalid payment amount");

    let err = ValidationError::MissingField("cvv".to_string());
    assert_eq!(format!("{}", err), "Missing field: cvv");
}

#[test]
fn test_processor_error_from() {
    let payment_err = PaymentError::InvalidCard;
    let processor_err: ProcessorError = payment_err.into();
    assert!(matches!(processor_err, ProcessorError::Payment(_)));

    let validation_err = ValidationError::InvalidAmount;
    let processor_err: ProcessorError = validation_err.into();
    assert!(matches!(processor_err, ProcessorError::Validation(_)));
}

#[test]
fn test_card_expiry() {
    // Not expired
    let card = Card::new("1234567890123456", 12, 2026, "123");
    assert!(!card.is_expired());

    // Expired (past year)
    let card = Card::new("1234567890123456", 12, 2024, "123");
    assert!(card.is_expired());

    // Expired (same year, past month)
    let card = Card::new("1234567890123456", 10, 2025, "123");
    assert!(card.is_expired());

    // Not expired (same year, future month)
    let card = Card::new("1234567890123456", 12, 2025, "123");
    assert!(!card.is_expired());
}

#[test]
fn test_validate_amount() {
    assert!(validate_amount(100.0).is_ok());
    assert!(validate_amount(0.01).is_ok());
    assert!(validate_amount(0.0).is_err());
    assert!(validate_amount(-50.0).is_err());
}

#[test]
fn test_validate_card_number() {
    assert!(validate_card_number("1234567890123456").is_ok());
    assert!(validate_card_number("123").is_err());
    assert!(validate_card_number("abcd567890123456").is_err());
    assert!(validate_card_number("12345678901234567").is_err());
}

#[test]
fn test_validate_expiry() {
    assert!(validate_expiry(1).is_ok());
    assert!(validate_expiry(12).is_ok());
    assert!(validate_expiry(0).is_err());
    assert!(validate_expiry(13).is_err());
}

#[test]
fn test_validate_card() {
    let valid_card = Card::new("1234567890123456", 12, 2026, "123");
    assert!(validate_card(&valid_card).is_ok());

    let invalid_card = Card::new("123", 12, 2026, "123");
    assert!(validate_card(&invalid_card).is_err());

    let invalid_expiry = Card::new("1234567890123456", 13, 2026, "123");
    assert!(validate_card(&invalid_expiry).is_err());
}

#[test]
fn test_validate_transaction() {
    let card = Card::new("1234567890123456", 12, 2026, "123");
    let transaction = Transaction::new(100.0, card, "Test");
    assert!(validate_transaction(&transaction).is_ok());

    let card = Card::new("123", 12, 2026, "123");
    let transaction = Transaction::new(100.0, card, "Test");
    assert!(validate_transaction(&transaction).is_err());

    let card = Card::new("1234567890123456", 12, 2026, "123");
    let transaction = Transaction::new(-50.0, card, "Test");
    assert!(validate_transaction(&transaction).is_err());
}

#[test]
fn test_process_payment_success() {
    let mut processor = PaymentProcessor::new(1000.0);
    let card = Card::new("1234567890123456", 12, 2026, "123");
    let transaction = Transaction::new(100.0, card, "Test purchase");

    let result = processor.process_payment(transaction);
    assert!(result.is_ok());

    let receipt = result.unwrap();
    assert_eq!(receipt.amount, 100.0);
    assert_eq!(receipt.status, "SUCCESS");
    assert_eq!(processor.account_balance, 900.0);
}

#[test]
fn test_process_payment_insufficient_funds() {
    let mut processor = PaymentProcessor::new(50.0);
    let card = Card::new("1234567890123456", 12, 2026, "123");
    let transaction = Transaction::new(100.0, card, "Test purchase");

    let result = processor.process_payment(transaction);
    assert!(result.is_err());

    if let Err(ProcessorError::Payment(PaymentError::InsufficientFunds {
        required,
        available,
    })) = result
    {
        assert_eq!(required, 100.0);
        assert_eq!(available, 50.0);
    } else {
        panic!("Expected InsufficientFunds error");
    }
}

#[test]
fn test_process_payment_expired_card() {
    let mut processor = PaymentProcessor::new(1000.0);
    let card = Card::new("1234567890123456", 10, 2024, "123");
    let transaction = Transaction::new(100.0, card, "Test purchase");

    let result = processor.process_payment(transaction);
    assert!(result.is_err());
    assert!(matches!(
        result,
        Err(ProcessorError::Payment(PaymentError::CardExpired))
    ));
}

#[test]
fn test_process_payment_invalid_card() {
    let mut processor = PaymentProcessor::new(1000.0);
    let card = Card::new("123", 12, 2026, "123");
    let transaction = Transaction::new(100.0, card, "Test purchase");

    let result = processor.process_payment(transaction);
    assert!(result.is_err());
    assert!(matches!(
        result,
        Err(ProcessorError::Validation(ValidationError::InvalidCardNumber))
    ));
}

#[test]
fn test_refund() {
    let mut processor = PaymentProcessor::new(1000.0);

    let result = processor.refund(100.0);
    assert!(result.is_ok());
    assert_eq!(processor.account_balance, 1100.0);

    let result = processor.refund(-50.0);
    assert!(result.is_err());
}

#[test]
fn test_batch_process_success() {
    let mut processor = PaymentProcessor::new(1000.0);

    let transactions = vec![
        Transaction::new(
            100.0,
            Card::new("1234567890123456", 12, 2026, "123"),
            "Batch 1",
        ),
        Transaction::new(
            50.0,
            Card::new("1234567890123456", 12, 2026, "123"),
            "Batch 2",
        ),
        Transaction::new(
            25.0,
            Card::new("1234567890123456", 12, 2026, "123"),
            "Batch 3",
        ),
    ];

    let result = processor.batch_process(transactions);
    assert!(result.is_ok());

    let receipts = result.unwrap();
    assert_eq!(receipts.len(), 3);
    assert_eq!(processor.account_balance, 825.0);
}

#[test]
fn test_batch_process_fails_on_error() {
    let mut processor = PaymentProcessor::new(100.0);

    let transactions = vec![
        Transaction::new(
            50.0,
            Card::new("1234567890123456", 12, 2026, "123"),
            "Batch 1",
        ),
        Transaction::new(
            200.0, // This will fail due to insufficient funds
            Card::new("1234567890123456", 12, 2026, "123"),
            "Batch 2",
        ),
        Transaction::new(
            25.0,
            Card::new("1234567890123456", 12, 2026, "123"),
            "Batch 3",
        ),
    ];

    let result = processor.batch_process(transactions);
    assert!(result.is_err());

    // First transaction should have succeeded
    assert_eq!(processor.account_balance, 50.0);
}
