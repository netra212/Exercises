# ⭐7 Optional: Payment Processor

A comprehensive exercise demonstrating advanced error handling in Rust with multiple modules, custom error types, and real-world payment processing scenarios.

## 🎯 Learning Objectives

- **Multi-module architecture** with error handling across module boundaries
- **Custom error types** with `Display` trait implementations
- **Error composition** using enums that wrap other error types
- **Error conversion** with the `From` trait for automatic error propagation
- **Validation patterns** with `Result` types
- **Batch processing** with fail-fast error handling

## 📁 Project Structure

```
src/
├── main.rs           # Entry point with demonstrations
├── errors.rs         # Custom error types (PaymentError, ValidationError, ProcessorError)
├── payment.rs        # Payment structures (Card, Transaction, Receipt)
├── validation.rs     # Validation functions
├── processor.rs      # Payment processor logic
└── setup/
    ├── solution_*.rs # Complete solutions
    └── test.rs       # Comprehensive tests
```

## 🔧 TODOs

### errors.rs (8 TODOs)
1. Define `PaymentError` enum variants
2. Define `ValidationError` enum variants
3. Define `ProcessorError` enum that wraps both
4-6. Implement `Display` trait for all error types
7-8. Implement `From` traits for error conversion

### payment.rs (1 TODO)
1. Implement `is_expired()` method for Card

### validation.rs (5 TODOs)
1. Implement `validate_amount()` - check positive amount
2. Implement `validate_card_number()` - check 16 digits
3. Implement `validate_expiry()` - check month 1-12
4. Implement `validate_card()` - validate all card fields
5. Implement `validate_transaction()` - validate transaction

### processor.rs (3 TODOs)
1. Implement `process_payment()` - main payment processing logic
2. Implement `refund()` - add amount back to balance
3. Implement `batch_process()` - process multiple transactions

## 🧪 Testing

Run tests with:
```bash
cargo test
```

All 16 tests should pass when the exercise is completed correctly.

## 🚀 Running

```bash
cargo run
```

Expected output demonstrates:
- ✓ Valid payment processing
- ✗ Invalid card number validation
- ✗ Expired card detection
- ✗ Insufficient funds handling
- ✗ Invalid amount validation
- ✓ Refund processing
- ✓ Batch payment processing

## 💡 Key Concepts

### Error Composition
```rust
pub enum ProcessorError {
    Payment(PaymentError),
    Validation(ValidationError),
}
```

### Error Conversion with `From`
```rust
impl From<PaymentError> for ProcessorError {
    fn from(err: PaymentError) -> Self {
        ProcessorError::Payment(err)
    }
}
```

This allows using `?` operator to automatically convert errors:
```rust
validate_transaction(&transaction)?;  // Auto-converts ValidationError to ProcessorError
```

### Fail-Fast Batch Processing
```rust
for transaction in transactions {
    let receipt = self.process_payment(transaction)?;  // Stops on first error
    receipts.push(receipt);
}
```

## 📚 Resources

- [The Rust Book - Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [Rust By Example - Error Handling](https://doc.rust-lang.org/rust-by-example/error.html)
- [From Trait Documentation](https://doc.rust-lang.org/std/convert/trait.From.html)
- [Display Trait Documentation](https://doc.rust-lang.org/std/fmt/trait.Display.html)
