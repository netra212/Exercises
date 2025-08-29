#[test]
fn test_late_excuse_struct_exists() {
    let source_code = get_source_code();
    let has_struct = source_code.contains("struct LateExcuse");
    assert!(has_struct, "LateExcuse struct should be defined");
}

#[test]
fn test_comparison_traits_implemented() {
    let source_code = get_source_code();
    let has_ord = source_code.contains("impl Ord for LateExcuse");
    let has_partial_eq = source_code.contains("impl PartialEq for LateExcuse");
    assert!(has_ord && has_partial_eq, "Ord and PartialEq traits should be implemented");
}

#[test]
fn test_effectiveness_method_exists() {
    let source_code = get_source_code();
    let has_effectiveness = source_code.contains("fn effectiveness(&self)");
    assert!(has_effectiveness, "effectiveness method should be defined");
}

#[test]
fn test_excuse_comparison() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::LateExcuse;

        let excuse1 = LateExcuse::new("Traffic was terrible", 3, 8, 12);
        let excuse2 = LateExcuse::new("My alarm didn't go off", 2, 5, 25);
        let excuse3 = LateExcuse::new("A llama stole my car keys", 9, 2, 1);

        // Test effectiveness calculation
        // excuse1: 3*5 + 8*10 - 12/20 = 15 + 80 - 0 = 95
        // excuse2: 2*5 + 5*10 - 25/20 = 10 + 50 - 1 = 59
        // excuse3: 9*5 + 2*10 - 1/20 = 45 + 20 - 0 = 65

        // Test comparison (excuse1=95 > excuse3=65 > excuse2=59)
        assert!(excuse1 > excuse2);
        assert!(excuse1 > excuse3);
        assert!(excuse3 > excuse2);

        // Test sorting
        let mut excuses = vec![excuse1, excuse2, excuse3];
        excuses.sort();
        assert_eq!(excuses[0].effectiveness(), 59);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::LateExcuse;

        let excuse1 = LateExcuse::new("Traffic was terrible", 3, 8, 12);
        let excuse2 = LateExcuse::new("My alarm didn't go off", 2, 5, 25);
        let excuse3 = LateExcuse::new("A llama stole my car keys", 9, 2, 1);

        // Test that text() returns non-empty strings
        assert!(!excuse1.text().is_empty(), "Excuse text should not be empty");
        assert!(!excuse2.text().is_empty(), "Excuse text should not be empty");
        assert!(!excuse3.text().is_empty(), "Excuse text should not be empty");

        // Test that effectiveness is calculated (not just returning 0)
        let eff1 = excuse1.effectiveness();
        let eff2 = excuse2.effectiveness();
        let eff3 = excuse3.effectiveness();
        assert!(eff1 > 0 || eff2 > 0 || eff3 > 0, "At least one excuse should have non-zero effectiveness");

        // Test comparison operators work (even if values are wrong)
        // These will fail with placeholder implementations
        assert!(excuse1 != excuse2, "Different excuses should not be equal");

        // Test that sorting compiles and runs
        let mut excuses = vec![excuse1, excuse2, excuse3];
        excuses.sort();
        // Verify that sorting did something meaningful
        let sorted_effs: Vec<u32> = excuses.iter().map(|e| e.effectiveness()).collect();
        assert!(
            sorted_effs[0] <= sorted_effs[1] && sorted_effs[1] <= sorted_effs[2],
            "Excuses should be sorted by effectiveness in ascending order"
        );
    }
}

fn get_source_code() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../late_excuse.rs")
    }
}
