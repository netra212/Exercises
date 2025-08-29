#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_add_elements_uses_extend_or_push() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_extend = source_code.contains(".extend(") || source_code.contains(".push(");
        assert!(has_extend, "add_elements should use .extend() or .push() to add elements");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement .extend() or .push()
        let source_code = get_source_code();
        let has_extend = source_code.contains(".extend(") || source_code.contains(".push(");
        assert!(has_extend, "add_elements should use .extend() or .push() to add elements");
    }
}

#[test]
fn test_remove_specific_item_uses_position_and_remove() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_position = source_code.contains(".position(") || source_code.contains(".iter().position(");
        let has_remove = source_code.contains(".remove(");
        assert!(has_position && has_remove, "remove_specific_item should use .position() to find and .remove() to delete element");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement .position() and .remove()
        let source_code = get_source_code();
        let has_position = source_code.contains(".position(") || source_code.contains(".iter().position(");
        let has_remove = source_code.contains(".remove(");
        assert!(has_position && has_remove, "remove_specific_item should use .position() to find and .remove() to delete element");
    }
}

#[test]
fn test_update_at_index_uses_indexing() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_indexing = source_code.contains("[index]") || source_code.contains(".get_mut(");
        assert!(has_indexing, "update_at_index should use indexing [index] or .get_mut() to update elements");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement indexing or .get_mut()
        let source_code = get_source_code();
        let has_indexing = source_code.contains("[index]") || source_code.contains(".get_mut(");
        assert!(has_indexing, "update_at_index should use indexing [index] or .get_mut() to update elements");
    }
}

#[test]
fn test_manage_vector_size_uses_pop() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_pop = source_code.contains(".pop()");
        assert!(has_pop, "manage_vector_size should use .pop() to remove last element");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement .pop()
        let source_code = get_source_code();
        let has_pop = source_code.contains(".pop()");
        assert!(has_pop, "manage_vector_size should use .pop() to remove last element");
    }
}

#[test]
fn test_functions_work_correctly() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::{add_elements, remove_specific_item, update_at_index, manage_vector_size};

        // Test add_elements
        let result = add_elements(vec![1, 2], &[3, 4]);
        assert_eq!(result, vec![1, 2, 3, 4]);

        // Test remove_specific_item
        let result = remove_specific_item(vec![1, 2, 3, 2], 2);
        assert_eq!(result, vec![1, 3, 2]); // Removes first occurrence

        // Test update_at_index
        let result = update_at_index(vec![1, 2, 3], 1, 5);
        assert_eq!(result, vec![1, 5, 3]);

        // Test manage_vector_size
        let (result, removed) = manage_vector_size(vec![1, 2, 3]);
        assert_eq!(result, vec![1, 2]);
        assert_eq!(removed, Some(3));
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{add_elements, remove_specific_item, update_at_index, manage_vector_size};

        // Test add_elements
        let result = add_elements(vec![1, 2], &[3, 4]);
        assert_eq!(result, vec![1, 2, 3, 4], "add_elements should add all elements to the end of the vector");

        // Test remove_specific_item
        let result = remove_specific_item(vec![1, 2, 3, 2], 2);
        assert_eq!(result, vec![1, 3, 2], "remove_specific_item should remove first occurrence of the specified value");

        // Test update_at_index
        let result = update_at_index(vec![1, 2, 3], 1, 5);
        assert_eq!(result, vec![1, 5, 3], "update_at_index should update value at specified index");

        // Test manage_vector_size
        let (result, removed) = manage_vector_size(vec![1, 2, 3]);
        assert_eq!(result, vec![1, 2], "manage_vector_size should return vector with last element removed");
        assert_eq!(removed, Some(3), "manage_vector_size should return the removed element");

        // Test manage_vector_size with empty vector
        let (result, removed) = manage_vector_size(vec![]);
        assert_eq!(result, vec![], "manage_vector_size should return empty vector when input is empty");
        assert_eq!(removed, None, "manage_vector_size should return None when removing from empty vector");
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