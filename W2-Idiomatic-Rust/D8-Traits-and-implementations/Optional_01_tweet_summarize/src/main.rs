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
// TODO: Define a trait called Summary with a required summarize_author() and a default summarize()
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
// TODO: Implement Summary for NewsArticle — summarize_author returns the author's name
#[cfg(not(all(feature = "solution", solution_exists)))]
impl Summary for NewsArticle {}

// TODO: Implement Summary for Tweet — summarize_author returns "@{username}"; override summarize
#[cfg(not(all(feature = "solution", solution_exists)))]
impl Summary for Tweet {}

// --------------- 4. OTHER FUNCTIONS ----------------
pub fn notify(item: &impl Summary) {
    // TODO: Print "Breaking news! {summary}" using the Summary trait
    println!("Breaking news! {}", item.summarize());
}

fn returns_summarizable() -> impl Summary {
    // TODO: Return a Tweet instance with appropriate values
    Tweet {
        username: String::from("@rustacean"),
        content: String::from("Learning Rust traits!"),
        reply: false,
        retweet: false,
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// Summary trait:
//   - Make summarize_author a required method (no default body) so implementors must override it
//   - Keep the default summarize() that calls summarize_author()
//   - Look up: trait required vs default methods
//
// impl Summary for NewsArticle:
//   - Override summarize_author to return self.author.clone() (or a formatted string)
//   - The default summarize() will be used automatically
//   - Look up: impl Trait for Struct, overriding methods
//
// impl Summary for Tweet:
//   - Override summarize_author to return format!("@{}", self.username)
//   - Override summarize to return format!("📰 {}: {}", self.username, self.content)
//   - Look up: overriding default trait implementations
//
// notify:
//   - Already calls item.summarize() — just needs the impls above to work
//   - Look up: impl Trait parameter syntax
//
// returns_summarizable:
//   - Already returns a Tweet — just needs Tweet to implement Summary correctly
//   - Look up: returning impl Trait from functions
