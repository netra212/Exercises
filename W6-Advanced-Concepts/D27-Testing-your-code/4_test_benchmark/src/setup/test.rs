#[test]
fn test_filter_customers_push() {
    use crate::Customer;

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::filter_customers_push;

        let customers = vec![
            Customer { id: 1, name: "Alice".to_string(), total_spent: 500.0 },
            Customer { id: 2, name: "Bob".to_string(), total_spent: 1500.0 },
            Customer { id: 3, name: "Charlie".to_string(), total_spent: 2000.0 },
            Customer { id: 4, name: "Diana".to_string(), total_spent: 800.0 },
        ];

        let premium = filter_customers_push(&customers);
        assert_eq!(premium.len(), 2, "Should filter 2 premium customers");
        assert_eq!(premium[0].name, "Bob");
        assert_eq!(premium[1].name, "Charlie");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::filter_customers_push;

        let customers = vec![
            Customer { id: 1, name: "Alice".to_string(), total_spent: 500.0 },
            Customer { id: 2, name: "Bob".to_string(), total_spent: 1500.0 },
        ];

        let premium = filter_customers_push(&customers);
        // Just check it compiles and returns something
        let _ = premium.len();
    }
}

#[test]
fn test_filter_customers_with_capacity() {
    use crate::Customer;

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::filter_customers_with_capacity;

        let customers = vec![
            Customer { id: 1, name: "Alice".to_string(), total_spent: 500.0 },
            Customer { id: 2, name: "Bob".to_string(), total_spent: 1500.0 },
            Customer { id: 3, name: "Charlie".to_string(), total_spent: 2000.0 },
            Customer { id: 4, name: "Diana".to_string(), total_spent: 800.0 },
        ];

        let premium = filter_customers_with_capacity(&customers);
        assert_eq!(premium.len(), 2, "Should filter 2 premium customers");
        assert_eq!(premium[0].name, "Bob");
        assert_eq!(premium[1].name, "Charlie");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::filter_customers_with_capacity;

        let customers = vec![
            Customer { id: 1, name: "Alice".to_string(), total_spent: 500.0 },
            Customer { id: 2, name: "Bob".to_string(), total_spent: 1500.0 },
        ];

        let premium = filter_customers_with_capacity(&customers);
        // Just check it compiles and returns something
        let _ = premium.len();
    }
}

fn get_source_code() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../lib.rs")
    }
}
