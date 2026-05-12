use crate::Playable;

#[test]
fn test_trait_definition_exists() {
    let source_code = get_source_code();
    let has_trait_definition = source_code.contains("trait ") && source_code.contains("Playable");
    assert!(has_trait_definition, "Should define a trait named Playable");
}

#[test]
fn test_trait_implementation_exists() {
    let source_code = get_source_code();
    let has_impl_for_video = source_code.contains("impl ") && source_code.contains("for VideoFile");
    let has_impl_for_audio = source_code.contains("impl ") && source_code.contains("for AudioFile");
    assert!(has_impl_for_video && has_impl_for_audio, "Should implement Playable trait for both VideoFile and AudioFile");
}

#[test]
fn test_create_video_file() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::create_video_file;
        let video = create_video_file("test.mp4".to_string(), 120, 50);
        assert_eq!(video.filename, "test.mp4");
        assert_eq!(video.duration_seconds, 120);
        assert_eq!(video.file_size_mb, 50);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::create_video_file;
        let video = create_video_file("test.mp4".to_string(), 120, 50);
        // Basic validation that struct was created properly
        assert_eq!(video.filename, "test.mp4");
        assert_eq!(video.duration_seconds, 120);
        assert_eq!(video.file_size_mb, 50);
    }
}

#[test]
fn test_create_audio_file() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::create_audio_file;
        let audio = create_audio_file("test.mp3".to_string(), 180, 5, 44100);
        assert_eq!(audio.filename, "test.mp3");
        assert_eq!(audio.duration_seconds, 180);
        assert_eq!(audio.file_size_mb, 5);
        assert_eq!(audio.sample_rate, 44100);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::create_audio_file;
        let audio = create_audio_file("test.mp3".to_string(), 180, 5, 44100);
        assert_eq!(audio.filename, "test.mp3");
        assert_eq!(audio.duration_seconds, 180);
        assert_eq!(audio.file_size_mb, 5);
        assert_eq!(audio.sample_rate, 44100);
    }
}

#[test]
fn test_trait_object_usage() {
    let source_code = get_source_code();
    let has_dyn_playable = source_code.contains("dyn Playable") || source_code.contains("&Playable");
    assert!(has_dyn_playable, "play_media_file should use trait objects (dyn Playable)");
}

#[test]
fn test_play_media_file() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::{create_video_file, play_media_file};
        let video = create_video_file("test.mp4".to_string(), 120, 50);
        let result = play_media_file(&video);
        assert!(result.contains("Playing") && result.contains("test.mp4"), "Should play the video file");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{create_video_file, play_media_file};
        let video = create_video_file("test.mp4".to_string(), 120, 50);
        let result = play_media_file(&video);
        assert!(result.contains("Playing") && result.contains("test.mp4"), "Should play the video file");
    }
}

#[test]
fn test_get_total_playtime() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::{create_video_file, create_audio_file, get_total_playtime};
        let video = create_video_file("test.mp4".to_string(), 120, 50);
        let audio = create_audio_file("test.mp3".to_string(), 180, 5, 44100);
        let media_collection: Vec<&dyn Playable> = vec![&video, &audio];
        let total = get_total_playtime(media_collection);
        assert_eq!(total, 300); // 120 + 180
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{create_video_file, create_audio_file, get_total_playtime};
        let video = create_video_file("test.mp4".to_string(), 120, 50);
        let audio = create_audio_file("test.mp3".to_string(), 180, 5, 44100);
        let media_collection: Vec<&dyn Playable> = vec![&video, &audio];
        let total = get_total_playtime(media_collection);
        assert_eq!(total, 300, "Should sum durations: 120 + 180 = 300");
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