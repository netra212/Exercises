#[test]
fn test_create_default_song_uses_default_trait() {
    let source_code = get_source_code();
    let has_default_call = source_code.contains("::default()") || source_code.contains("Default::default()");
    assert!(has_default_call, "create_default_song should use Default::default() or ::default()");
}

#[test]
fn test_create_default_song_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    let song = crate::setup::solution::create_default_song();

    #[cfg(not(all(feature = "solution", solution_exists)))]
    let song = crate::create_default_song();

    assert_eq!(song.title, "");
    assert_eq!(song.duration_seconds, 0);
    assert_eq!(song.track_number, 0);
    assert_eq!(song.plays_count, 0);
}

#[test]
fn test_create_partial_song_uses_struct_update_syntax() {
    let source_code = get_source_code();
    let has_struct_update = source_code.contains("..Default::default()") || source_code.contains("..default()");
    assert!(has_struct_update, "create_partial_song should use ..Default::default() struct update syntax");
}

#[test]
fn test_create_partial_song_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    let song = crate::setup::solution::create_partial_song("Test Song", 180);

    #[cfg(not(all(feature = "solution", solution_exists)))]
    let song = crate::create_partial_song("Test Song", 180);

    assert_eq!(song.title, "Test Song");
    assert_eq!(song.duration_seconds, 180);
    assert_eq!(song.track_number, 0);
    assert_eq!(song.plays_count, 0);
}

#[test]
fn test_reset_song_stats_uses_field_assignment() {
    let source_code = get_source_code();
    let has_plays_reset = source_code.contains("song.plays_count") && source_code.contains("= 0");
    assert!(has_plays_reset, "reset_song_stats should set plays_count field to 0");
}

#[test]
fn test_reset_song_stats_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::{Song, reset_song_stats};
        let mut song = Song {
            title: "Test".to_string(),
            duration_seconds: 200,
            track_number: 5,
            plays_count: 999,
        };
        reset_song_stats(&mut song);
        assert_eq!(song.plays_count, 0);
        assert_eq!(song.title, "Test");
        assert_eq!(song.duration_seconds, 200);
        assert_eq!(song.track_number, 5);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let mut song = crate::Song {
            title: "Test".to_string(),
            duration_seconds: 200,
            track_number: 5,
            plays_count: 999,
        };
        crate::reset_song_stats(&mut song);
        assert_eq!(song.plays_count, 0);
        assert_eq!(song.title, "Test");
        assert_eq!(song.duration_seconds, 200);
        assert_eq!(song.track_number, 5);
    }
}

#[test]
fn test_validate_song_data_uses_string_and_numeric_checks() {
    let source_code = get_source_code();
    let has_string_check = source_code.contains(".is_empty()") || source_code.contains("!= \"\"");
    let has_duration_check = source_code.contains("duration_seconds") && source_code.contains("> 0");
    assert!(has_string_check && has_duration_check,
            "validate_song_data should check both title emptiness and duration > 0");
}

#[test]
fn test_validate_song_data_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::{Song, validate_song_data};
        let default_song = Song::default();
        let valid_song = Song { title: "Valid Song".to_string(), duration_seconds: 180, ..Default::default() };
        let invalid_title = Song { title: "".to_string(), duration_seconds: 180, ..Default::default() };
        let invalid_duration = Song { title: "No Duration".to_string(), duration_seconds: 0, ..Default::default() };

        assert!(!validate_song_data(&default_song));
        assert!(validate_song_data(&valid_song));
        assert!(!validate_song_data(&invalid_title));
        assert!(!validate_song_data(&invalid_duration));
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let default_song = crate::Song::default();
        let valid_song = crate::Song { title: "Valid Song".to_string(), duration_seconds: 180, ..Default::default() };
        let invalid_title = crate::Song { title: "".to_string(), duration_seconds: 180, ..Default::default() };
        let invalid_duration = crate::Song { title: "No Duration".to_string(), duration_seconds: 0, ..Default::default() };

        assert!(!crate::validate_song_data(&default_song));
        assert!(crate::validate_song_data(&valid_song));
        assert!(!crate::validate_song_data(&invalid_title));
        assert!(!crate::validate_song_data(&invalid_duration));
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
