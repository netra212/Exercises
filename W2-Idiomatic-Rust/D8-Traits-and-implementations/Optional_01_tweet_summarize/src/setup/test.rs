#[test]
fn test_summary_trait_exists() {
    let source_code = get_source_code();
    let has_trait = source_code.contains("trait Summary");
    assert!(has_trait, "Summary trait should be defined");
}

#[test]
fn test_summary_trait_has_default_implementation() {
    let source_code = get_source_code();
    let has_default = source_code.contains("fn summarize(&self) -> String");
    assert!(has_default, "Summary trait should have summarize method with default implementation");
}

#[test]
fn test_structs_implement_summary() {
    let source_code = get_source_code();
    let has_tweet_impl = source_code.contains("impl Summary for Tweet");
    let has_article_impl = source_code.contains("impl Summary for NewsArticle");
    assert!(has_tweet_impl && has_article_impl, "Both Tweet and NewsArticle should implement Summary");
}

#[test]
fn test_summary_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::{NewsArticle, Summary, Tweet};

        let tweet = Tweet {
            username: String::from("testuser"),
            content: String::from("Test content"),
            reply: false,
            retweet: false,
        };

        let article = NewsArticle {
            author: String::from("Test Author"),
            headline: String::from("Test Headline"),
            content: String::from("Test content"),
        };

        // Test that summarize works
        let tweet_summary = tweet.summarize();
        assert!(tweet_summary.contains("testuser"));

        let article_summary = article.summarize();
        assert!(article_summary.contains("Test Author"));
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{NewsArticle, Summary, Tweet};

        let tweet = Tweet {
            username: String::from("testuser"),
            content: String::from("Test content"),
            reply: false,
            retweet: false,
        };

        let article = NewsArticle {
            author: String::from("Test Author"),
            headline: String::from("Test Headline"),
            content: String::from("Test content"),
        };

        // Test that summarize returns non-empty strings
        let tweet_summary = tweet.summarize();
        assert!(!tweet_summary.is_empty(), "Tweet summarize should return a non-empty string");
        assert!(tweet_summary.contains("testuser"), "Tweet summary should contain the username");

        let article_summary = article.summarize();
        assert!(!article_summary.is_empty(), "Article summarize should return a non-empty string");
        assert!(article_summary.contains("Test Author"), "Article summary should contain the author");

        // Test summarize_author returns non-empty
        let tweet_author = tweet.summarize_author();
        assert!(!tweet_author.is_empty(), "Tweet summarize_author should return a non-empty string");

        let article_author = article.summarize_author();
        assert!(!article_author.is_empty(), "Article summarize_author should return a non-empty string");
    }
}

fn get_source_code() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../main.rs")
    }
}
