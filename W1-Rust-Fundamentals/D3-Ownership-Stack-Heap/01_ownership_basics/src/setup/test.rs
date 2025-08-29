#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_create_music_collection() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::create_music_collection;
        let collection = create_music_collection();
        assert_eq!(collection.len(), 3);
        assert!(collection.iter().all(|song| !song.is_empty()));
    }

    let source_code = get_source_code();
    let uses_to_string = source_code.contains(".to_string()");
    let uses_string_from = source_code.contains("String::from(");
    assert!(uses_to_string || uses_string_from, "create_music_collection should use String conversion methods");
}

#[test]
fn test_transfer_song_ownership() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::transfer_song_ownership;
        let songs = vec!["Test Song".to_string()];
        let result = transfer_song_ownership(songs);
        assert!(!result.is_empty());
    }

    let source_code = get_source_code();
    let uses_for_loop = source_code.contains("for ") && source_code.contains(" in ");
    let uses_iter = source_code.contains(".iter()");
    assert!(uses_for_loop || uses_iter, "transfer_song_ownership should iterate over the songs collection");
}

#[test]
fn test_copy_track_number() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::copy_track_number;
        let (original, copy) = copy_track_number(42);
        assert_eq!(original, 42);
        assert_eq!(copy, 42);
    }

    let source_code = get_source_code();
    let assigns_copy = source_code.contains("let copy = track") || source_code.contains("let copy = ");
    assert!(assigns_copy, "copy_track_number should demonstrate copying primitive values");
}

#[test]
fn test_demonstrate_ownership_rules() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::demonstrate_ownership_rules;
        let songs = vec!["Test Song".to_string()];
        let result = demonstrate_ownership_rules(songs, 1);
        assert!(result.contains("Track #1"));
    }

    let source_code = get_source_code();
    let uses_format = source_code.contains("format!(");
    let uses_string_interpolation = source_code.contains("{}");
    assert!(uses_format && uses_string_interpolation, "demonstrate_ownership_rules should use format! macro with string interpolation");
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