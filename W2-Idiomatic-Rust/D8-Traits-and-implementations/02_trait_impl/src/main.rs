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

// TODO: Define a trait called Playable with methods: play(&self)->String, get_duration(&self)->u32, get_info(&self)->String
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
#[cfg(not(all(feature = "solution", solution_exists)))]
impl Playable for VideoFile {}

// TODO: Implement the Playable trait for AudioFile
#[cfg(not(all(feature = "solution", solution_exists)))]
impl Playable for AudioFile {}

pub fn create_video_file(filename: String, duration: u32, size: u32) -> VideoFile {
    // TODO: Create a new VideoFile instance
    VideoFile {
        filename,
        duration_seconds: duration,
        file_size_mb: size,
    }
}

pub fn create_audio_file(filename: String, duration: u32, size: u32, sample_rate: u32) -> AudioFile {
    // TODO: Create a new AudioFile instance
    AudioFile {
        filename,
        duration_seconds: duration,
        file_size_mb: size,
        sample_rate,
    }
}

pub fn play_media_file(media: &dyn Playable) -> String {
    // TODO: Use trait object to play any type that implements Playable
    media.play()
}

pub fn get_total_playtime(media_files: Vec<&dyn Playable>) -> u32 {
    // TODO: Calculate total duration of all media files using trait methods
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// Playable trait default methods:
//   - Override play(), get_duration(), get_info() in each impl block
//   - For VideoFile: play returns something like "Playing video: {filename}", get_duration returns duration_seconds
//   - For AudioFile: similar but include sample_rate in get_info
//   - Look up: trait method overriding, self field access
//
// impl Playable for VideoFile / AudioFile:
//   - Add method bodies inside the impl block
//   - Look up: implementing traits for structs, overriding default methods
//
// play_media_file / get_total_playtime:
//   - Already call the right trait methods — just need the impls above to work
//   - Look up: trait objects (&dyn Trait), dynamic dispatch
