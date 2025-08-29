#[test]
fn test_animal_trait_exists() {
    let source_code = get_source_code();
    let has_trait = source_code.contains("trait Animal");
    assert!(has_trait, "Animal trait should be defined");
}

#[test]
fn test_marker_traits_exist() {
    let source_code = get_source_code();
    let has_not_dangerous = source_code.contains("trait NotDangerous");
    let has_dangerous = source_code.contains("trait Dangerous");
    assert!(has_not_dangerous && has_dangerous, "NotDangerous and Dangerous marker traits should be defined");
}

#[test]
fn test_person_struct_with_where_clause() {
    let source_code = get_source_code();
    let has_person = source_code.contains("struct Person");
    let has_where = source_code.contains("where");
    assert!(has_person && has_where, "Person struct should be defined with where clause for trait bounds");
}

#[test]
fn test_animal_implementations() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::{Bear, Cat, Dog, Tiger};
        use crate::setup::solution::{Animal, Dangerous, NotDangerous};

        // Check that safe animals implement NotDangerous
        fn is_not_dangerous<T: NotDangerous>(_: &T) {}
        is_not_dangerous(&Dog {});
        is_not_dangerous(&Cat {});

        // Check that dangerous animals implement Dangerous
        fn is_dangerous<T: Dangerous>(_: &T) {}
        is_dangerous(&Bear {});
        is_dangerous(&Tiger {});
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{Bear, Cat, Dog, Tiger};
        use crate::{Animal, Dangerous, NotDangerous};
        use std::io::{self, Write};

        // Check that safe animals implement NotDangerous
        fn is_not_dangerous<T: NotDangerous>(_: &T) {}
        is_not_dangerous(&Dog {});
        is_not_dangerous(&Cat {});

        // Check that dangerous animals implement Dangerous
        fn is_dangerous<T: Dangerous>(_: &T) {}
        is_dangerous(&Bear {});
        is_dangerous(&Tiger {});

        // Test that make_sound prints something meaningful
        let dog = Dog {};
        let cat = Cat {};
        let bear = Bear {};
        let tiger = Tiger {};

        // Capture output for testing (we can't easily test println! output,
        // but we can at least verify the method exists and compiles)
        dog.make_sound();
        cat.make_sound();
        bear.make_sound();
        tiger.make_sound();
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
