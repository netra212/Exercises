#[cfg(test)]
mod setup;

fn main() {
    let tweet = Tweet {
        username: String::from("@evermint"),
        content: String::from("This is my tweet!"),
        reply: false,
        retweet: false,
    };

    let article = NewsArticle {
        author: String::from("John Doe"),
        headline: String::from("Headline of the article"),
        content: String::from("This is the content of the article"),
    };

    notify(&article);

    println!("Tweet summary: {}", tweet.summarize());
    println!("Article summary: {}", article.summarize());

    println!(
        "Returns summarizable: {}",
        returns_summarizable().summarize()
    );
}

// --------------- 1. SUMMARY TRAIT ----------------
// TODO: Define a trait called Summary with:
// - A required method summarize_author that returns a String
// - A default implementation for summarize that uses summarize_author
// Research: Traits with default implementations in Rust
pub trait Summary {
    fn summarize_author(&self) -> String {
        "TODO: Implement summarize_author".to_string()
    }

    fn summarize(&self) -> String {
        format!("(📍) Read more from {}...", self.summarize_author())
    }
}

// --------------- 2. STRUCTS ----------------
pub struct NewsArticle {
    pub headline: String,
    pub author: String,
    pub content: String,
}
pub struct Tweet {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool,
}

// --------------- 3. IMPLEMENTATIONS ----------------
// TODO: Implement Summary for NewsArticle
// - summarize_author should return the author's name
// - Use the default implementation for summarize
// Research: Implementing traits with some default methods
#[cfg(not(all(feature = "solution", solution_exists)))]
impl Summary for NewsArticle {}

// TODO: Implement Summary for Tweet
// - summarize_author should return "@{username}"
// - Override summarize to return "📰 {username}: {content}"
// Research: Overriding default trait implementations
#[cfg(not(all(feature = "solution", solution_exists)))]
impl Summary for Tweet {}

// --------------- 4. OTHER FUNCTIONS ----------------
pub fn notify(item: &impl Summary) {
    // TODO: Print "Breaking news! {summary}" using the Summary trait
    // Research: Using trait bounds with impl Trait syntax
    println!("Breaking news! {}", item.summarize());
}

fn returns_summarizable() -> impl Summary {
    // TODO: Return a Tweet instance with appropriate values
    // Research: Returning impl Trait from functions
    Tweet {
        username: String::from("@rustacean"),
        content: String::from("Learning Rust traits!"),
        reply: false,
        retweet: false,
    }
}
