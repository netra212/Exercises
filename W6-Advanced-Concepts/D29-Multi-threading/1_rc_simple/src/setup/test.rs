#[test]
fn test_rc_import() {
    let source_code = get_source_code();
    let has_rc_import = source_code.contains("use std::rc::Rc");
    assert!(has_rc_import, "Should import Rc from std::rc");
}

#[test]
fn test_create_rc_instance() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use std::rc::Rc;
        let document = Rc::new("📄 Project Requirements v1.0");
        assert_eq!(*document, "📄 Project Requirements v1.0", "Should create Rc with document");
        assert_eq!(Rc::strong_count(&document), 1, "Initial reference count should be 1");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_rc_new = source_code.contains("Rc::new");
        assert!(has_rc_new, "Should use Rc::new() to create an Rc instance");
    }
}

#[test]
fn test_clone_references() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use std::rc::Rc;
        let document = Rc::new("📄 Project Requirements v1.0");
        let alice_view = Rc::clone(&document);
        let bob_view = Rc::clone(&document);

        assert_eq!(Rc::strong_count(&document), 3, "Should have 3 references after cloning");
        assert_eq!(*alice_view, "📄 Project Requirements v1.0", "Alice's view should reference same data");
        assert_eq!(*bob_view, "📄 Project Requirements v1.0", "Bob's view should reference same data");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_rc_clone = source_code.contains("Rc::clone");
        assert!(has_rc_clone, "Should use Rc::clone() to create additional references");
    }
}

#[test]
fn test_count_references() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use std::rc::Rc;
        let document = Rc::new("📄 Project Requirements v1.0");
        assert_eq!(Rc::strong_count(&document), 1);

        let _alice = Rc::clone(&document);
        assert_eq!(Rc::strong_count(&document), 2);

        let _bob = Rc::clone(&document);
        assert_eq!(Rc::strong_count(&document), 3);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_strong_count = source_code.contains("Rc::strong_count");
        assert!(has_strong_count, "Should use Rc::strong_count() to track reference count");
    }
}

#[test]
fn test_drop_references() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::demonstrate_rc;
        let (count1, count2, count3, count4) = demonstrate_rc();

        assert_eq!(count1, 1, "Initial count should be 1");
        assert_eq!(count2, 2, "Count should be 2 after Alice starts viewing");
        assert_eq!(count3, 3, "Count should be 3 after Bob starts viewing");
        assert_eq!(count4, 2, "Count should be 2 after Alice finishes viewing");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_drop = source_code.contains("drop(");
        assert!(has_drop, "Should use drop() to manually drop references");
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
