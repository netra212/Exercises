use super::{
    create_audio_file, create_video_file, get_total_playtime, play_media_file, AudioFile,
    Playable, VideoFile,
};

#[test]
fn test_create_video_file() {
    let video = create_video_file("movie.mp4".to_string(), 7200, 1024);

    assert_eq!(video.filename, "movie.mp4");
    assert_eq!(video.duration_seconds, 7200);
    assert_eq!(video.file_size_mb, 1024);
}

#[test]
fn test_create_audio_file() {
    let audio = create_audio_file("song.mp3".to_string(), 180, 5, 44100);

    assert_eq!(audio.filename, "song.mp3");
    assert_eq!(audio.duration_seconds, 180);
    assert_eq!(audio.file_size_mb, 5);
    assert_eq!(audio.sample_rate, 44100);
}

#[test]
fn test_video_get_duration() {
    let video = create_video_file("test.mp4".to_string(), 3600, 512);

    assert_eq!(video.get_duration(), 3600);
}

#[test]
fn test_audio_get_duration() {
    let audio = create_audio_file("test.mp3".to_string(), 240, 8, 48000);

    assert_eq!(audio.get_duration(), 240);
}

#[test]
fn test_play_media_file() {
    let video = create_video_file("movie.mp4".to_string(), 7200, 1024);
    let audio = create_audio_file("song.mp3".to_string(), 180, 5, 44100);

    // Test that play returns a String (doesn't panic)
    let _ = play_media_file(&video);
    let _ = play_media_file(&audio);
}

#[test]
fn test_get_total_playtime() {
    let video = create_video_file("movie.mp4".to_string(), 7200, 1024);
    let audio = create_audio_file("song.mp3".to_string(), 180, 5, 44100);

    let media_collection: Vec<&dyn Playable> = vec![&video, &audio];
    let total = get_total_playtime(media_collection);

    assert_eq!(total, 7380);
}
