#[cfg(test)]
mod setup;

pub struct VideoFile {
    pub filename: String,
    pub duration_seconds: u32,
    pub file_size_mb: u32,
}

pub struct AudioFile {
    pub filename: String,
    pub duration_seconds: u32,
    pub file_size_mb: u32,
    pub sample_rate: u32,
}

// TODO: Define a trait called Playable with the following methods:
// - play(&self) -> String
// - get_duration(&self) -> u32
// - get_info(&self) -> String
// Research: How to define traits in Rust
pub trait Playable {
    fn play(&self) -> String {
        "TODO: Implement play method".to_string()
    }
    fn get_duration(&self) -> u32 {
        0
    }
    fn get_info(&self) -> String {
        "TODO: Implement get_info method".to_string()
    }
}

// TODO: Implement the Playable trait for VideoFile
// Research: How to implement traits for structs
#[cfg(not(all(feature = "solution", solution_exists)))]
impl Playable for VideoFile {}

// TODO: Implement the Playable trait for AudioFile
// Research: Implementing the same trait for different types
#[cfg(not(all(feature = "solution", solution_exists)))]
impl Playable for AudioFile {}

pub fn create_video_file(filename: String, duration: u32, size: u32) -> VideoFile {
    // TODO: Create a new VideoFile instance
    // Research: Struct initialization in Rust
    VideoFile {
        filename,
        duration_seconds: duration,
        file_size_mb: size,
    }
}

pub fn create_audio_file(filename: String, duration: u32, size: u32, sample_rate: u32) -> AudioFile {
    // TODO: Create a new AudioFile instance
    // Research: Struct initialization with multiple fields
    AudioFile {
        filename,
        duration_seconds: duration,
        file_size_mb: size,
        sample_rate,
    }
}

pub fn play_media_file(media: &dyn Playable) -> String {
    // TODO: Use trait object to play any type that implements Playable
    // Research: Trait objects and dynamic dispatch
    media.play()
}

pub fn get_total_playtime(media_files: Vec<&dyn Playable>) -> u32 {
    // TODO: Calculate total duration of all media files using trait methods
    // Research: Iterating over trait objects and calling trait methods
    media_files.iter().map(|media| media.get_duration()).sum()
}

fn main() {
    println!("=== Media Player with Custom Traits ===");

    let video = create_video_file("movie.mp4".to_string(), 7200, 1024);
    let audio = create_audio_file("song.mp3".to_string(), 180, 5, 44100);

    println!("{}", play_media_file(&video));
    println!("{}", play_media_file(&audio));

    let media_collection: Vec<&dyn Playable> = vec![&video, &audio];
    let total_time = get_total_playtime(media_collection);
    println!("Total playtime: {} seconds", total_time);
}
