#[cfg(test)]
mod setup;

const SONG_LIBRARY: [&str; 4] = ["Bohemian Rhapsody", "Stairway to Heaven", "Hotel California", "Sweet Child O' Mine"];

fn create_music_collection() -> Vec<String> {
    // TODO: Create a collection of 3 song titles from the library
    // Research: Look up Vec creation methods and String conversion in Rust documentation
    vec![]
}

fn transfer_song_ownership(songs: Vec<String>) -> Vec<String> {
    // TODO: Take ownership of the songs collection and return it after processing
    // Research: Understanding ownership transfer and move semantics in Rust
    vec![]
}

fn copy_track_number(track: i32) -> (i32, i32) {
    // TODO: Return both the original track number and a copy
    // Research: Copy trait and how primitive types behave differently from heap data
    (0, 0)
}

fn demonstrate_ownership_rules(songs: Vec<String>, track: i32) -> String {
    // TODO: Use both parameters to create a formatted playlist entry
    // Research: How to use owned data without losing access to it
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
