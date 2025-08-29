use super::*;

#[cfg(all(feature = "solution", solution_exists))]
use crate::setup::solution::*;

#[cfg(not(all(feature = "solution", solution_exists)))]
use crate::*;

#[test]
fn test_build_podcast_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    let podcast = solution::build_podcast("Test Show", "Host Name", 10);

    #[cfg(not(all(feature = "solution", solution_exists)))]
    let podcast = build_podcast("Test Show", "Host Name", 10);

    assert_eq!(podcast.title, "Test Show");
    assert_eq!(podcast.host, "Host Name");
    assert_eq!(podcast.episode_number, 10);
}

#[test]
fn test_create_episode_batch_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    let batch = solution::create_episode_batch("Test Show", "Host", 5, 3);

    #[cfg(not(all(feature = "solution", solution_exists)))]
    let batch = create_episode_batch("Test Show", "Host", 5, 3);

    assert_eq!(batch.len(), 3);
    assert_eq!(batch[0].episode_number, 5);
    assert_eq!(batch[1].episode_number, 6);
    assert_eq!(batch[2].episode_number, 7);
    for episode in &batch {
        assert_eq!(episode.title, "Test Show");
        assert_eq!(episode.host, "Host");
    }
}

#[test]
fn test_validate_podcast_data_functionality() {
    let valid_podcast = Podcast::new("Valid Show", "Valid Host", 1);
    let invalid_podcast1 = Podcast::new("", "Host", 1);
    let invalid_podcast2 = Podcast::new("Show", "", 1);
    let invalid_podcast3 = Podcast::new("Show", "Host", 0);

    #[cfg(all(feature = "solution", solution_exists))]
    {
        assert!(solution::validate_podcast_data(&valid_podcast));
        assert!(!solution::validate_podcast_data(&invalid_podcast1));
        assert!(!solution::validate_podcast_data(&invalid_podcast2));
        assert!(!solution::validate_podcast_data(&invalid_podcast3));
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        assert!(validate_podcast_data(&valid_podcast));
        assert!(!validate_podcast_data(&invalid_podcast1));
        assert!(!validate_podcast_data(&invalid_podcast2));
        assert!(!validate_podcast_data(&invalid_podcast3));
    }
}

#[test]
fn test_clone_podcast_series_functionality() {
    let original = Podcast::new("Original Show", "Original Host", 100);
    let new_episodes = vec![200, 201, 202];

    #[cfg(all(feature = "solution", solution_exists))]
    let series = solution::clone_podcast_series(&original, &new_episodes);

    #[cfg(not(all(feature = "solution", solution_exists)))]
    let series = clone_podcast_series(&original, &new_episodes);

    assert_eq!(series.len(), 3);
    for (i, episode) in series.iter().enumerate() {
        assert_eq!(episode.title, "Original Show");
        assert_eq!(episode.host, "Original Host");
        assert_eq!(episode.episode_number, new_episodes[i]);
    }
}

#[test]
fn test_build_podcast_uses_constructor() {
    #[cfg(all(feature = "solution", solution_exists))]
    let podcast = solution::build_podcast("Show", "Host", 1);

    #[cfg(not(all(feature = "solution", solution_exists)))]
    let podcast = build_podcast("Show", "Host", 1);

    assert_eq!(podcast.title, "Show");
    assert_eq!(podcast.host, "Host");
    assert_eq!(podcast.episode_number, 1);
}

#[test]
fn test_create_episode_batch_uses_loop() {
    #[cfg(all(feature = "solution", solution_exists))]
    let batch = solution::create_episode_batch("Show", "Host", 10, 5);

    #[cfg(not(all(feature = "solution", solution_exists)))]
    let batch = create_episode_batch("Show", "Host", 10, 5);

    assert_eq!(batch.len(), 5);
    for i in 0..5 {
        assert_eq!(batch[i].episode_number, 10 + i as i32);
    }
}