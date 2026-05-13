use std::default;

#[cfg(test)]
mod setup;

#[derive(Debug, Default)]
struct Song {
    title: String,
    duration_seconds: u32,
    track_number: u32,
    plays_count: u32,
}

fn create_default_song() -> Song {
    // TODO: Create a Song using the Default trait
    // Research: Look up Default trait usage in Rust documentation
    Song {
        title: String::default(),
        duration_seconds: 0,
        track_number: 0,
        plays_count: 0,
    }
}

fn create_partial_song(_title: &str, _duration: u32) -> Song {
    // TODO: Create a Song with custom title and duration, but default other fields
    // Research: How to use ..Default::default() syntax for struct update
    Song {
        title: _title.to_string(),
        duration_seconds: _duration,
        ..Song::default()
    }
}

fn reset_song_stats(_song: &mut Song) {
    // TODO: Reset plays_count to default (0) while keeping other fields
    // Research: How to selectively reset fields to their default values
    _song.plays_count = Default::default()
}

fn validate_song_data(_song: &Song) -> bool {
    // TODO: Return true if song has non-default title and duration > 0
    // Research: How to compare strings for emptiness and check numeric values
    _song.title.is_empty() && _song.duration_seconds > 0
}

fn main() {
    println!("=== Song Default Pattern ===");

    // Test your implementations
    let default_song = create_default_song();
    println!("Default song: {:?}", default_song);

    let partial_song = create_partial_song("Bohemian Rhapsody", 355);
    println!("Partial song: {:?}", partial_song);

    let mut song_with_plays = Song {
        title: "Hotel California".to_string(),
        duration_seconds: 391,
        track_number: 1,
        plays_count: 1000,
    };

    println!("Song before reset: {:?}", song_with_plays);
    reset_song_stats(&mut song_with_plays);
    println!("Song after reset: {:?}", song_with_plays);

    println!("Default song valid? {}", validate_song_data(&default_song));
    println!("Partial song valid? {}", validate_song_data(&partial_song));
}
