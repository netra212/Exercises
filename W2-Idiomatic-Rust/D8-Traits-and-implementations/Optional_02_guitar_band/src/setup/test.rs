#[test]
fn test_musician_structs_exist() {
    let source_code = get_source_code();
    let has_guitarist = source_code.contains("struct Guitarist");
    let has_drummer = source_code.contains("struct Drummer");
    let has_vocalist = source_code.contains("struct Vocalist");
    assert!(has_guitarist && has_drummer && has_vocalist, "All musician structs should be defined");
}

#[test]
fn test_band_member_enum_exists() {
    let source_code = get_source_code();
    let has_band_member = source_code.contains("enum BandMember");
    assert!(has_band_member, "BandMember enum should be defined");
}

#[test]
fn test_practice_method_exists() {
    let source_code = get_source_code();
    let has_practice = source_code.contains("fn practice(&mut self)");
    assert!(has_practice, "Practice method should be implemented");
}

#[test]
fn test_musician_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::{Drummer, Guitarist, Vocalist};

        let mut guitarist = Guitarist::new();
        guitarist.practice();
        assert_eq!(guitarist.solos(), 2, "Guitarist should have 2 solos after practice");

        let mut drummer = Drummer::new();
        drummer.practice();
        assert_eq!(drummer.beats(), 5, "Drummer should have 5 beats after practice");

        let mut vocalist = Vocalist::new("soprano");
        vocalist.practice();
        assert_eq!(vocalist.high_notes(), 3, "Soprano vocalist should have 3 high notes after practice");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{Drummer, Guitarist, Vocalist};

        // Test Guitarist
        let mut guitarist = Guitarist::new();
        guitarist.practice();
        assert!(guitarist.solos() > 0, "Guitarist should have solos after practice (expected 2, got 0)");
        assert!(!guitarist.play().is_empty(), "Guitarist play should return a non-empty string");

        // Test Drummer
        let mut drummer = Drummer::new();
        drummer.practice();
        assert!(drummer.beats() > 0, "Drummer should have beats after practice (expected 5, got 0)");
        assert!(!drummer.play().is_empty(), "Drummer play should return a non-empty string");

        // Test Vocalist
        let mut vocalist = Vocalist::new("soprano");
        vocalist.practice();
        assert!(vocalist.high_notes() > 0, "Vocalist should have high notes after practice (expected 3, got 0)");
        assert!(!vocalist.voice_type().is_empty(), "Vocalist voice_type should return a non-empty string");
        assert!(!vocalist.play().is_empty(), "Vocalist play should return a non-empty string");

        // Test voice type changes
        vocalist.set_voice_type("tenor");
        assert_eq!(vocalist.voice_type(), "tenor", "Voice type should be updated to tenor");

        vocalist.change_voice_type_to_baritone();
        assert_eq!(vocalist.voice_type(), "baritone", "Voice type should be updated to baritone");
    }
}

fn get_source_code() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../musician.rs")
    }
}
