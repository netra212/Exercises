#[test]
fn test_arc_mutex_wrapper() {
    let source_code = get_source_code();
    let has_arc = source_code.contains("Arc::new(");
    let has_mutex = source_code.contains("Mutex::new(");
    assert!(has_arc && has_mutex, "AuditLog should be wrapped in Arc::new(Mutex::new(...))");
}

#[test]
fn test_arc_clone() {
    let source_code = get_source_code();
    let has_arc_clone = source_code.contains("Arc::clone(");
    assert!(has_arc_clone, "Should use Arc::clone() to create references for each thread");
}

#[test]
fn test_mutex_lock() {
    let source_code = get_source_code();
    let has_lock = source_code.contains(".lock().unwrap()");
    assert!(has_lock, "Should use .lock().unwrap() to access the Mutex data");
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
