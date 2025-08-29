#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_create_inventory_uses_insert() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_insert = source_code.contains(".insert(");
        assert!(has_insert, "create_inventory should use .insert() method to add items");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement .insert()
        let source_code = get_source_code();
        let has_insert = source_code.contains(".insert(");
        assert!(has_insert, "create_inventory should use .insert() method to add items");
    }
}

#[test]
fn test_update_stock_uses_insert() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_insert = source_code.contains(".insert(");
        assert!(has_insert, "update_stock should use .insert() method to update quantities");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement .insert()
        let source_code = get_source_code();
        let has_insert = source_code.contains(".insert(");
        assert!(has_insert, "update_stock should use .insert() method to update quantities");
    }
}

#[test]
fn test_check_availability_uses_contains_key_or_get() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_check = source_code.contains(".contains_key(") || source_code.contains(".get(");
        assert!(has_check, "check_availability should use .contains_key() or .get() to check for items");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement .contains_key() or .get()
        let source_code = get_source_code();
        let has_check = source_code.contains(".contains_key(") || source_code.contains(".get(");
        assert!(has_check, "check_availability should use .contains_key() or .get() to check for items");
    }
}

#[test]
fn test_add_new_item_safely_uses_entry() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_entry = source_code.contains(".entry(") && source_code.contains(".or_insert(");
        assert!(has_entry, "add_new_item_safely should use .entry() and .or_insert() for safe insertion");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement .entry() and .or_insert()
        let source_code = get_source_code();
        let has_entry = source_code.contains(".entry(") && source_code.contains(".or_insert(");
        assert!(has_entry, "add_new_item_safely should use .entry() and .or_insert() for safe insertion");
    }
}

#[test]
fn test_functions_work_correctly() {

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::{create_inventory, update_stock, check_availability, add_new_item_safely};

        // Test create_inventory
        let inventory = create_inventory();
        assert_eq!(inventory.len(), 3);
        assert_eq!(inventory.get("apples"), Some(&50));

        // Test update_stock
        let updated = update_stock(inventory, "oranges", 40);
        assert_eq!(updated.get("oranges"), Some(&40));

        // Test check_availability
        let available = check_availability(&updated, "apples");
        assert_eq!(available, true);
        let not_available = check_availability(&updated, "grapes");
        assert_eq!(not_available, false);

        // Test add_new_item_safely
        let with_grapes = add_new_item_safely(updated, "grapes", 15);
        assert_eq!(with_grapes.get("grapes"), Some(&15));

        // Test that it doesn't overwrite existing items
        let no_overwrite = add_new_item_safely(with_grapes, "apples", 999);
        assert_eq!(no_overwrite.get("apples"), Some(&50)); // Should still be 50, not 999
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{create_inventory, update_stock, check_availability, add_new_item_safely};

        // Test create_inventory
        let inventory = create_inventory();
        assert_eq!(inventory.len(), 3, "create_inventory should return 3 items");
        assert_eq!(inventory.get("apples"), Some(&50), "create_inventory should contain 'apples' with quantity 50");
        assert_eq!(inventory.get("bananas"), Some(&30), "create_inventory should contain 'bananas' with quantity 30");
        assert_eq!(inventory.get("oranges"), Some(&25), "create_inventory should contain 'oranges' with quantity 25");

        // Test update_stock
        let updated = update_stock(inventory, "oranges", 40);
        assert_eq!(updated.get("oranges"), Some(&40), "update_stock should update oranges quantity to 40");

        // Test check_availability
        let available = check_availability(&updated, "apples");
        assert_eq!(available, true, "check_availability should return true for existing items with quantity > 0");
        let not_available = check_availability(&updated, "grapes");
        assert_eq!(not_available, false, "check_availability should return false for non-existing items");

        // Test add_new_item_safely
        let with_grapes = add_new_item_safely(updated, "grapes", 15);
        assert_eq!(with_grapes.get("grapes"), Some(&15), "add_new_item_safely should add new item 'grapes' with quantity 15");

        // Test that it doesn't overwrite existing items
        let no_overwrite = add_new_item_safely(with_grapes, "apples", 999);
        assert_eq!(no_overwrite.get("apples"), Some(&50), "add_new_item_safely should not overwrite existing items");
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