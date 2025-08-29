#[test]
fn test_balloon_struct_exists() {
    let source_code = get_source_code();
    let has_struct = source_code.contains("struct Balloon");
    assert!(has_struct, "Should define a Balloon struct");

    let has_color_field = source_code.contains("color:");
    assert!(has_color_field, "Balloon struct should have a color field");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::Balloon;
        let balloon = Balloon {
            color: String::from("Red"),
        };
        assert_eq!(balloon.color, "Red");
    }
}

#[test]
fn test_rc_new_usage() {
    let source_code = get_source_code();
    let has_rc_new = source_code.contains("Rc::new(");
    assert!(has_rc_new, "Should use Rc::new() to create a reference-counted Balloon");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::Balloon;
        use std::rc::Rc;

        let balloon = Rc::new(Balloon {
            color: String::from("Blue"),
        });
        assert_eq!(Rc::strong_count(&balloon), 1);
        assert_eq!(balloon.color, "Blue");
    }
}

#[test]
fn test_rc_clone_usage() {
    let source_code = get_source_code();
    let has_rc_clone = source_code.contains("Rc::clone(");
    assert!(has_rc_clone, "Should use Rc::clone() to create additional references to the balloon");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::Balloon;
        use std::rc::Rc;

        let balloon1 = Rc::new(Balloon {
            color: String::from("Green"),
        });
        let balloon2 = Rc::clone(&balloon1);

        assert_eq!(Rc::strong_count(&balloon1), 2);
        assert_eq!(balloon1.color, balloon2.color);
    }
}

#[test]
fn test_rc_strong_count_usage() {
    let source_code = get_source_code();
    let has_strong_count = source_code.contains("Rc::strong_count(");
    assert!(has_strong_count, "Should use Rc::strong_count() to track the number of references");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::Balloon;
        use std::rc::Rc;

        let balloon1 = Rc::new(Balloon {
            color: String::from("Yellow"),
        });
        assert_eq!(Rc::strong_count(&balloon1), 1);

        {
            let _balloon2 = Rc::clone(&balloon1);
            assert_eq!(Rc::strong_count(&balloon1), 2);
            let _balloon3 = Rc::clone(&balloon1);
            assert_eq!(Rc::strong_count(&balloon1), 3);
        }

        assert_eq!(Rc::strong_count(&balloon1), 1);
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
