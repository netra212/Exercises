#[test]
fn test_document_struct_exists() {
    let source_code = get_source_code();
    let has_struct = source_code.contains("struct Document");
    assert!(has_struct, "Should define a Document struct");

    let has_title_field = source_code.contains("title:");
    assert!(has_title_field, "Document struct should have a title field");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::Document;
        let document = Document {
            title: String::from("Test Document"),
        };
        assert_eq!(document.title, "Test Document");
    }
}

#[test]
fn test_rc_new_usage() {
    let source_code = get_source_code();
    let has_rc_new = source_code.contains("Rc::new(");
    assert!(has_rc_new, "Should use Rc::new() to create a reference-counted Document");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::Document;
        use std::rc::Rc;

        let document = Rc::new(Document {
            title: String::from("Project Plan"),
        });
        assert_eq!(Rc::strong_count(&document), 1);
        assert_eq!(document.title, "Project Plan");
    }
}

#[test]
fn test_rc_clone_usage() {
    let source_code = get_source_code();
    let has_rc_clone = source_code.contains("Rc::clone(");
    assert!(has_rc_clone, "Should use Rc::clone() to create additional references to the document");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::Document;
        use std::rc::Rc;

        let document1 = Rc::new(Document {
            title: String::from("Design Spec"),
        });
        let document2 = Rc::clone(&document1);

        assert_eq!(Rc::strong_count(&document1), 2);
        assert_eq!(document1.title, document2.title);
    }
}

#[test]
fn test_rc_strong_count_usage() {
    let source_code = get_source_code();
    let has_strong_count = source_code.contains("Rc::strong_count(");
    assert!(has_strong_count, "Should use Rc::strong_count() to track the number of references");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::Document;
        use std::rc::Rc;

        let document1 = Rc::new(Document {
            title: String::from("API Docs"),
        });
        assert_eq!(Rc::strong_count(&document1), 1);

        {
            let _document2 = Rc::clone(&document1);
            assert_eq!(Rc::strong_count(&document1), 2);
            let _document3 = Rc::clone(&document1);
            assert_eq!(Rc::strong_count(&document1), 3);
        }

        assert_eq!(Rc::strong_count(&document1), 1);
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
