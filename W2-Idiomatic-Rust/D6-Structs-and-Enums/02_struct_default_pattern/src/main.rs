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
    Song {
        title: String::new(),
        duration_seconds: 0,
        track_number: 0,
        plays_count: 0,
    }
}

fn create_partial_song(_title: &str, _duration: u32) -> Song {
    // TODO: Create a Song with custom title and duration, but default other fields
    Song {
        title: String::new(),
        duration_seconds: 0,
        track_number: 0,
        plays_count: 0,
    }
}

fn reset_song_stats(_song: &mut Song) {
    // TODO: Reset plays_count to default (0) while keeping other fields
}

fn validate_song_data(_song: &Song) -> bool {
    // TODO: Return true if song has non-default title and duration > 0
    false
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// create_default_song:
//   - The struct derives Default, so you can call Song::default()
//   - Look up: Default trait, derive macro
//
// create_partial_song:
//   - Use struct update syntax: Song { title: ..., duration_seconds: ..., ..Song::default() }
//   - Look up: struct update syntax (..Default::default())
//
// reset_song_stats:
//   - Simply set song.plays_count = 0
//   - Look up: mutable references, field assignment
//
// validate_song_data:
//   - Check that title is not empty (!song.title.is_empty()) and duration_seconds > 0
//   - Look up: String::is_empty(), boolean operators