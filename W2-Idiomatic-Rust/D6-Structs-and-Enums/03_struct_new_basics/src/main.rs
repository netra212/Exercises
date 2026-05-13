#[cfg(test)]
mod setup;

pub struct Podcast {
    pub title: String,
    pub host: String,
    pub episode_number: i32,
}

impl Podcast {
    // Constructor Pattern in Rust.
    pub fn new(title: &str, host: &str, episode_number: i32) -> Self {
        Podcast {
            title: title.to_string(),
            host: host.to_string(),
            episode_number,
        }
    }

    pub fn play(&self) {
        println!(
            "Playing episode {} of {} hosted by {}.",
            self.episode_number, self.title, self.host
        );
    }
}

fn build_podcast(_title: &str, _host: &str, _episode: i32) -> Podcast {
    // TODO: Use the Podcast::new() constructor to create a new podcast
    Podcast::new(_title, _host, _episode)
}

fn create_episode_batch(
    _show_title: &str,
    _host: &str,
    _start_episode: i32,
    _count: i32,
) -> Vec<Podcast> {
    // TODO: Create multiple podcast episodes using the constructor

    let mut episodes = vec![];
    for episode_num in _start_episode.._start_episode + _count {
        episodes.push(Podcast::new(_show_title, _host, episode_num));
    }
    episodes
}

fn validate_podcast_data(_podcast: &Podcast) -> bool {
    // TODO: Return true if podcast has non-empty title, host, and episode_number > 0
    !_podcast.title.is_empty() && !_podcast.host.is_empty() && _podcast.episode_number > 0
}

fn clone_podcast_series(_original: &Podcast, _new_episodes: &[i32]) -> Vec<Podcast> {
    // TODO: Create new podcasts with same title and host but different episode numbers
    let mut cloned_podcast = vec![];
    for &episode_num in _new_episodes {
        cloned_podcast.push(Podcast::new(&_original.title, &_original.host, episode_num));
    }
    cloned_podcast
    // new_episodes
    //     .iter()
    //     .map(|&ep_num| Podcast::new(&original.title, &original.host, ep_num))
    //     .collect()
}

fn main() {
    println!("=== Podcast Constructor Patterns ===");

    // Test your implementations
    let podcast1 = build_podcast("The Tim Ferriss Show", "Tim Ferriss", 715);
    podcast1.play();

    let batch = create_episode_batch("Serial", "Sarah Koenig", 1, 3);
    println!("Created {} episodes", batch.len());
    for episode in &batch {
        episode.play();
    }

    let original = Podcast::new("This American Life", "Ira Glass", 800);
    println!("Original valid? {}", validate_podcast_data(&original));

    let series = clone_podcast_series(&original, &[801, 802, 803]);
    println!("Cloned {} episodes", series.len());
    for episode in &series {
        episode.play();
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// build_podcast:
//   - Call Podcast::new() with the parameters directly
//   - Look up: associated functions, constructor pattern
//
// create_episode_batch:
//   - Use a loop (or range + map) to create episodes numbered start_episode through start_episode + count - 1
//   - Look up: for loops with ranges, Vec::push(), collect()
//
// validate_podcast_data:
//   - Check each field: non-empty strings and positive episode number
//   - Look up: String::is_empty(), && operator
//
// clone_podcast_series:
//   - For each episode number in new_episodes, create a Podcast using the original's title and host
//   - Look up: iter(), map(), collect(), cloning strings
