#[test]
fn test_my_option_enum_exists() {
    let source_code = get_source_code();
    let has_enum = source_code.contains("enum MyOption");
    assert!(has_enum, "MyOption enum should be defined");
}

#[test]
fn test_find_index_function_exists() {
    let source_code = get_source_code();
    let has_function = source_code.contains("fn find_index");
    assert!(has_function, "find_index function should be defined");
}

#[test]
fn test_find_index_uses_enumerate() {
    let source_code = get_source_code();
    let has_enumerate = source_code.contains(".enumerate()");
    assert!(has_enumerate, "find_index should use enumerate() for iteration");
}

#[test]
fn test_find_index_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::{find_index, MyOption};

        let numbers = vec![10, 20, 30, 40, 50];

        // Test finding an existing value
        let result = find_index(&numbers, 30);
        match result {
            MyOption::Some(index) => assert_eq!(index, 2),
            MyOption::None => panic!("Expected Some(2), got None"),
        }

        // Test not finding a value
        let result2 = find_index(&numbers, 25);
        match result2 {
            MyOption::Some(_) => panic!("Expected None, got Some"),
            MyOption::None => {},
        }

        // Test finding first element
        let result3 = find_index(&numbers, 10);
        match result3 {
            MyOption::Some(index) => assert_eq!(index, 0),
            MyOption::None => panic!("Expected Some(0), got None"),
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
