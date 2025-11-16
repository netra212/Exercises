#[test]
fn test_mutex_new_usage() {
    let source_code = get_source_code();
    let has_mutex_new = source_code.contains("Mutex::new(");
    assert!(has_mutex_new, "Should use Mutex::new() to create a mutex");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use std::sync::Mutex;
        let printer = Mutex::new("Settings: Color");
        let guard = printer.lock().unwrap();
        assert_eq!(*guard, "Settings: Color", "Mutex should contain initial value");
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
        let printer = Mutex::new("Settings: Color");
        let guard = printer.lock().unwrap();
        assert_eq!(*guard, "Settings: Color");
    }
}

#[test]
fn test_mutex_modification() {
    let source_code = get_source_code();
    let has_deref_assign = source_code.contains("*config =");
    assert!(has_deref_assign, "Should use dereferencing (*) to modify the mutex value");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use std::sync::Mutex;
        let printer = Mutex::new("Settings: Color");
        {
            let mut guard = printer.lock().unwrap();
            *guard = "Settings: Black & White";
        }
        let guard = printer.lock().unwrap();
        assert_eq!(*guard, "Settings: Black & White", "Mutex value should be modified");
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
        let printer = Mutex::new("Settings: Color");

        // First scope - modify
        {
            let mut guard = printer.lock().unwrap();
            *guard = "Settings: Black & White";
        } // Guard dropped, mutex unlocked

        // Second scope - read modified value
        {
            let guard = printer.lock().unwrap();
            assert_eq!(*guard, "Settings: Black & White", "Second scope should see the modified value");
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
