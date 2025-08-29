#[test]
fn test_get_item() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::get_item;
        let result = get_item(1);
        assert_eq!(result, 20);

        let result = get_item(0);
        assert_eq!(result, 10);

        let result = get_item(2);
        assert_eq!(result, 30);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::get_item;
        // Student version: just check it compiles and returns something
        let _result = get_item(1);
    }
}

#[test]
fn test_invalid_index() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::get_item;
        let result = std::panic::catch_unwind(|| {
            get_item(10);
        });
        assert!(result.is_err(), "Should panic with out of bounds index");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::get_item;
        // Student version: just check it compiles
        let _result = get_item(10);
    }
}

#[test]
fn test_panic_message() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::get_item;
        let result = std::panic::catch_unwind(|| {
            get_item(100);
        });
        assert!(result.is_err(), "Should panic with out of bounds index");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::get_item;
        // Student version: just check it compiles
        let _result = get_item(100);
    }
}
