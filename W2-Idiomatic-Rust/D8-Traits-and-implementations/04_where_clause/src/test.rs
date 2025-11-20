use super::{analyze_collection, process_and_display, Employee};

#[test]
fn test_process_and_display() {
    let emp = Employee {
        name: "Alice".to_string(),
        id: 101,
        department: "Engineering".to_string(),
    };

    let processed = process_and_display(emp);

    assert_eq!(processed.name, "Alice");
    assert_eq!(processed.id, 101);
    assert_eq!(processed.department, "Engineering");
}

#[test]
fn test_analyze_collection_empty() {
    let employees: Vec<Employee> = vec![];

    let (count, duplicate) = analyze_collection(employees);

    assert_eq!(count, 0);
    assert!(duplicate.is_none());
}

#[test]
fn test_analyze_collection_no_duplicates() {
    let employees = vec![
        Employee {
            name: "Alice".to_string(),
            id: 101,
            department: "Engineering".to_string(),
        },
        Employee {
            name: "Bob".to_string(),
            id: 102,
            department: "Marketing".to_string(),
        },
    ];

    let (count, duplicate) = analyze_collection(employees);

    assert_eq!(count, 2);
    assert!(duplicate.is_none());
}

#[test]
fn test_analyze_collection_with_duplicates() {
    let employees = vec![
        Employee {
            name: "Alice".to_string(),
            id: 101,
            department: "Engineering".to_string(),
        },
        Employee {
            name: "Alice".to_string(),
            id: 101,
            department: "Engineering".to_string(),
        },
    ];

    let (count, duplicate) = analyze_collection(employees);

    assert_eq!(count, 2);
    assert!(duplicate.is_some());
    assert_eq!(duplicate.unwrap().name, "Alice");
}
