#[cfg(test)]
mod setup;

mod errors;
mod payment;
mod validation;
mod processor;

use payment::{Card, Transaction};
use processor::PaymentProcessor;

/* ========================================================== */
/*                      🦀 MAIN 🦀                            */
/* ========================================================== */

fn main() {
    let mut processor = PaymentProcessor::new(1000.0);

    println!("=== Payment Processing System ===\n");
    println!("Initial balance: ${}\n", processor.account_balance);

    // Valid payment
    println!("=== Valid Payment ===");
    let card1 = Card::new("1234567890123456", 12, 2026, "123");
    let transaction1 = Transaction::new(100.0, card1, "Product purchase");

    match processor.process_payment(transaction1) {
        Ok(receipt) => println!("✓ Payment successful! ID: {}, Status: {}", receipt.transaction_id, receipt.status),
        Err(err) => println!("✗ Payment failed: {}", err),
    }
    println!("Balance after: ${}\n", processor.account_balance);

    // Invalid card number
    println!("=== Invalid Card Number ===");
    let card2 = Card::new("123", 12, 2026, "123");
    let transaction2 = Transaction::new(50.0, card2, "Invalid card");

    match processor.process_payment(transaction2) {
        Ok(receipt) => println!("✓ Payment successful! ID: {}", receipt.transaction_id),
        Err(err) => println!("✗ Payment failed: {}", err),
    }
    println!();

    // Expired card
    println!("=== Expired Card ===");
    let card3 = Card::new("1234567890123456", 10, 2024, "123");
    let transaction3 = Transaction::new(75.0, card3, "Expired card test");

    match processor.process_payment(transaction3) {
        Ok(receipt) => println!("✓ Payment successful! ID: {}", receipt.transaction_id),
        Err(err) => println!("✗ Payment failed: {}", err),
    }
    println!();

    // Insufficient funds
    println!("=== Insufficient Funds ===");
    let card4 = Card::new("1234567890123456", 12, 2026, "123");
    let transaction4 = Transaction::new(2000.0, card4, "Large purchase");

    match processor.process_payment(transaction4) {
        Ok(receipt) => println!("✓ Payment successful! ID: {}", receipt.transaction_id),
        Err(err) => println!("✗ Payment failed: {}", err),
    }
    println!();

    // Invalid amount
    println!("=== Invalid Amount ===");
    let card5 = Card::new("1234567890123456", 12, 2026, "123");
    let transaction5 = Transaction::new(-50.0, card5, "Negative amount");

    match processor.process_payment(transaction5) {
        Ok(receipt) => println!("✓ Payment successful! ID: {}", receipt.transaction_id),
        Err(err) => println!("✗ Payment failed: {}", err),
    }
    println!();

    // Refund
    println!("=== Refund ===");
    match processor.refund(100.0) {
        Ok(()) => println!("✓ Refund successful!"),
        Err(err) => println!("✗ Refund failed: {}", err),
    }
    println!("Balance after refund: ${}\n", processor.account_balance);

    // Batch processing
    println!("=== Batch Processing ===");
    let transactions = vec![
        Transaction::new(50.0, Card::new("1234567890123456", 12, 2026, "123"), "Batch 1"),
        Transaction::new(30.0, Card::new("1234567890123456", 12, 2026, "123"), "Batch 2"),
        Transaction::new(20.0, Card::new("1234567890123456", 12, 2026, "123"), "Batch 3"),
    ];

    match processor.batch_process(transactions) {
        Ok(receipts) => println!("✓ Processed {} payments successfully!", receipts.len()),
        Err(err) => println!("✗ Batch processing failed: {}", err),
    }
    println!("Final balance: ${}", processor.account_balance);
}
