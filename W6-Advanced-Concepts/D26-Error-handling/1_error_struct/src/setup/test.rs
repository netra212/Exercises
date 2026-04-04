#[test]
fn test_order_error_enum_variants() {
    let source_code = get_source_code();
    let has_out_of_stock = source_code.contains("OutOfStock");
    let has_invalid_quantity = source_code.contains("InvalidQuantity");
    let has_payment_failed = source_code.contains("PaymentFailed");
    assert!(has_out_of_stock && has_invalid_quantity && has_payment_failed,
            "OrderError should have OutOfStock, InvalidQuantity, and PaymentFailed variants");
}

#[test]
fn test_display_implementation() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::OrderError;
        let out_of_stock = OrderError::OutOfStock;
        let msg = format!("{}", out_of_stock);
        assert!(msg.contains("out of stock") || msg.contains("OutOfStock"),
                "Display should provide meaningful error message for OutOfStock");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_display_impl = source_code.contains("impl fmt::Display") || source_code.contains("impl Display");
        assert!(has_display_impl, "OrderError should implement the Display trait");
    }
}

#[test]
fn test_place_order_function() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::place_order;

        let out_of_stock = place_order("phone-soldout");
        assert!(out_of_stock.is_err(), "Should return OutOfStock error for soldout items");

        let invalid_qty = place_order("tablet-qty0");
        assert!(invalid_qty.is_err(), "Should return InvalidQuantity error for qty0");

        let payment_failed = place_order("monitor-nopay");
        assert!(payment_failed.is_err(), "Should return PaymentFailed error for nopay");

        let success = place_order("laptop");
        assert!(success.is_ok(), "Should succeed for valid order");
        let msg = success.unwrap();
        assert!(msg.contains("Order placed"), "Success message should contain 'Order placed'");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::place_order;
        let result = place_order("phone-soldout");
        let _ = result.is_err();
    }
}

fn get_source_code() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../main.rs")
    }
}
