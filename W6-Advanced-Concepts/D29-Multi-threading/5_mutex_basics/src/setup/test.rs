#[test]
fn test_mutex_new_usage() {
    let source_code = get_source_code();
    let has_mutex_new = source_code.contains("Mutex::new(");
    assert!(has_mutex_new, "Should use Mutex::new() to create a mutex");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use std::sync::Mutex;
        let toy_box = Mutex::new("Teddy Bear");
        let guard = toy_box.lock().unwrap();
        assert_eq!(*guard, "Teddy Bear", "Mutex should contain initial value");
    }
}

#[test]
fn test_lock_unwrap_usage() {
    let source_code = get_source_code();
    let has_lock_unwrap = source_code.contains(".lock().unwrap()");
    assert!(has_lock_unwrap, "Should use .lock().unwrap() to acquire mutex lock");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use std::sync::Mutex;
        let toy_box = Mutex::new("Teddy Bear");
        let guard = toy_box.lock().unwrap();
        assert_eq!(*guard, "Teddy Bear");
    }
}

#[test]
fn test_mutex_modification() {
    let source_code = get_source_code();
    let has_deref_assign = source_code.contains("*my_turn =");
    assert!(has_deref_assign, "Should use dereferencing (*) to modify the mutex value");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use std::sync::Mutex;
        let toy_box = Mutex::new("Teddy Bear");
        {
            let mut guard = toy_box.lock().unwrap();
            *guard = "Happy Teddy Bear";
        }
        let guard = toy_box.lock().unwrap();
        assert_eq!(*guard, "Happy Teddy Bear", "Mutex value should be modified");
    }
}

#[test]
fn test_multiple_lock_scopes() {
    let source_code = get_source_code();
    let lock_count = source_code.matches(".lock().unwrap()").count();
    assert!(lock_count >= 2, "Should lock the mutex at least twice in different scopes");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use std::sync::Mutex;
        let toy_box = Mutex::new("Teddy Bear");

        // First scope - modify
        {
            let mut guard = toy_box.lock().unwrap();
            *guard = "Happy Teddy Bear";
        } // Guard dropped, mutex unlocked

        // Second scope - read modified value
        {
            let guard = toy_box.lock().unwrap();
            assert_eq!(*guard, "Happy Teddy Bear", "Second scope should see the modified value");
        }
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
