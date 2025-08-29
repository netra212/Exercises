#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_first_push() {
    let source_code = get_source_code();
    let has_push_10 = source_code.contains("numbers.push(10)");
    assert!(has_push_10, "TODO 1: Should push 10 as first element - replace numbers.push(0) with numbers.push(10)");
}

#[test]
fn test_remaining_pushes() {
    let source_code = get_source_code();
    let has_push_20 = source_code.contains("numbers.push(20)");
    let has_push_30 = source_code.contains("numbers.push(30)");
    let has_push_40 = source_code.contains("numbers.push(40)");
    let has_push_50 = source_code.contains("numbers.push(50)");

    assert!(
        has_push_20 && has_push_30 && has_push_40 && has_push_50,
        "TODO 2: Should push elements 20, 30, 40, 50 - replace the four push(0) calls with correct values"
    );
}

#[test]
fn test_with_capacity() {
    let source_code = get_source_code();
    let has_with_capacity = source_code.contains("Vec::with_capacity(10)");
    assert!(has_with_capacity, "TODO 3: Should use Vec::with_capacity(10) - replace Vec::new() on the 'reserved' line with Vec::with_capacity(10)");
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