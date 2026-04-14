#[cfg(test)]
mod setup;

const SONG_LIBRARY: [&str; 4] = ["Bohemian Rhapsody", "Stairway to Heaven", "Hotel California", "Sweet Child O' Mine"];

fn create_music_collection() -> Vec<String> {
    // TODO: Build a Vec of 3 song title Strings from SONG_LIBRARY
    vec![]
}

fn transfer_song_ownership(songs: Vec<String>) -> Vec<String> {
    // TODO: Take ownership of the songs collection, process it, and return it
    vec![]
}

fn copy_track_number(track: i32) -> (i32, i32) {
    // TODO: Return both the original track number and a copy of it
    (0, 0)
}

fn demonstrate_ownership_rules(songs: Vec<String>, track: i32) -> String {
    // TODO: Create a formatted playlist entry using both owned parameters
    String::new()
}

fn main() {
    println!("=== Music Library Ownership Demo ===");

    // Test your implementations
    let collection = create_music_collection();
    println!("Music collection: {:?}", collection);

    let processed = transfer_song_ownership(collection);
    println!("Processed songs: {:?}", processed);

    let track_num = 42;
    let (original, copy) = copy_track_number(track_num);
    println!("Original: {}, Copy: {}", original, copy);

    let playlist_entry = demonstrate_ownership_rules(processed, track_num);
    println!("Playlist entry: {}", playlist_entry);
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// create_music_collection:
//   - String values can be created from &str with several conversion methods
//   - Look up: String::from, to_string, to_owned, vec! macro
//
// transfer_song_ownership:
//   - When a Vec is passed by value, the function takes full ownership; just return it
//   - Look up: move semantics, ownership transfer
//
// copy_track_number:
//   - Primitive types like i32 implement Copy, so they are duplicated automatically
//   - Look up: Copy trait, stack vs heap
//
// demonstrate_ownership_rules:
//   - Use format! to combine the owned data into a single String
//   - Look up: format! macro, string formatting
