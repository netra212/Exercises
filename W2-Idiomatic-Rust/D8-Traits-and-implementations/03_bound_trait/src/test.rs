use super::{compare_and_display, find_and_display, print_and_clone, process_collection, Book, Person};

#[test]
fn test_print_and_clone_person() {
    let person = Person {
        name: "Alice".to_string(),
        age: 30,
    };

    let cloned = print_and_clone(person.clone());

    assert_eq!(cloned.name, "Alice");
    assert_eq!(cloned.age, 30);
}

#[test]
fn test_print_and_clone_book() {
    let book = Book {
        title: "Rust Programming".to_string(),
        pages: 500,
    };

    let cloned = print_and_clone(book.clone());

    assert_eq!(cloned.title, "Rust Programming");
    assert_eq!(cloned.pages, 500);
}

#[test]
fn test_compare_and_display_equal() {
    let person1 = Person {
        name: "Alice".to_string(),
        age: 30,
    };
    let person2 = Person {
        name: "Alice".to_string(),
        age: 30,
    };

    let result = compare_and_display(person1, person2);

    assert!(result);
}

#[test]
fn test_compare_and_display_not_equal() {
    let person1 = Person {
        name: "Alice".to_string(),
        age: 30,
    };
    let person2 = Person {
        name: "Bob".to_string(),
        age: 25,
    };

    let result = compare_and_display(person1, person2);

    assert!(!result);
}

#[test]
fn test_process_collection() {
    let people = vec![
        Person {
            name: "Alice".to_string(),
            age: 30,
        },
        Person {
            name: "Bob".to_string(),
            age: 25,
        },
    ];

    let processed = process_collection(people);

    assert_eq!(processed.len(), 2);
    assert_eq!(processed[0].name, "Alice");
    assert_eq!(processed[1].name, "Bob");
}

#[test]
fn test_find_and_display_found() {
    let books = vec![
        Book {
            title: "Rust Programming".to_string(),
            pages: 500,
        },
        Book {
            title: "Python Basics".to_string(),
            pages: 300,
        },
    ];

    let target = Book {
        title: "Rust Programming".to_string(),
        pages: 500,
    };

    let result = find_and_display(books, target);

    assert!(result.is_some());
    assert_eq!(result.unwrap().title, "Rust Programming");
}

#[test]
fn test_find_and_display_not_found() {
    let books = vec![
        Book {
            title: "Rust Programming".to_string(),
            pages: 500,
        },
    ];

    let target = Book {
        title: "Unknown Book".to_string(),
        pages: 100,
    };

    let result = find_and_display(books, target);

    assert!(result.is_none());
}
