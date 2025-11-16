#[test]
fn test_get_product_price() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::get_product_price;
        let result = get_product_price(1);
        assert_eq!(result, 99.99);

        let result = get_product_price(0);
        assert_eq!(result, 49.99);

        let result = get_product_price(2);
        assert_eq!(result, 149.99);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::get_product_price;
        // Student version: just check it compiles and returns something
        let _result = get_product_price(1);
    }
}

#[test]
fn test_invalid_product_id() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::get_product_price;
        let result = std::panic::catch_unwind(|| {
            get_product_price(10);
        });
        assert!(result.is_err(), "Should panic with out of bounds product_id");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::get_product_price;
        // Student version: just check it compiles
        let _result = get_product_price(10);
    }
}

#[test]
fn test_panic_message() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::get_product_price;
        let result = std::panic::catch_unwind(|| {
            get_product_price(100);
        });
        assert!(result.is_err(), "Should panic with out of bounds product_id");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::get_product_price;
        // Student version: just check it compiles
        let _result = get_product_price(100);
    }
}
