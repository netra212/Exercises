use super::Person;

#[test]
fn test_person_default() {
    let person = Person::default();

    assert_eq!(person.first_name, "John");
    assert_eq!(person.last_name, "Doe");
    assert_eq!(person.age, 25);
    assert_eq!(person.location, "New York");
}

#[test]
fn test_person_partial_override() {
    let person = Person {
        first_name: "Samantha".into(),
        ..Person::default()
    };

    assert_eq!(person.first_name, "Samantha");
    assert_eq!(person.last_name, "Doe");
    assert_eq!(person.age, 25);
    assert_eq!(person.location, "New York");
}

#[test]
fn test_person_full_override() {
    let person = Person {
        first_name: "Alice".into(),
        last_name: "Smith".into(),
        age: 30,
        location: "London".into(),
    };

    assert_eq!(person.first_name, "Alice");
    assert_eq!(person.last_name, "Smith");
    assert_eq!(person.age, 30);
    assert_eq!(person.location, "London");
}
