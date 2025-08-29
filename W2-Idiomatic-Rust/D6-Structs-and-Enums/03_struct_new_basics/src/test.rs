use super::*;

#[test]
fn test_podcast_creation() {
    let podcast = Podcast::new("This American Life", "Ira Glass", 800);
    assert_eq!(podcast.title, "This American Life");
    assert_eq!(podcast.host, "Ira Glass");
    assert_eq!(podcast.episode_number, 800);
}

#[test]
fn test_podcast_with_episode_one() {
    let podcast = Podcast::new("StartUp", "Alex Blumberg", 1);
    assert_eq!(podcast.episode_number, 1);
}
