use std::fmt::format;

#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

struct Movie {
    title: String,
    director: String,
    year: i32,
}

fn create_movie(_title: &str, _director: &str, _year: i32) -> Movie {
    // TODO: Create a Movie struct instance with the given parameters
    // Research: Look up struct instantiation syntax in Rust documentation
    Movie {
        title: _title.to_string(),
        director: _director.to_string(),
        year: _year,
    }
}

fn update_movie_year(_movie: &mut Movie, _new_year: i32) {
    // TODO: Update the year field of the given movie
    // Research: How to modify struct fields through mutable references
    _movie.year = _new_year;
}

fn format_movie_display(_movie: &Movie) -> String {
    // TODO: Create a formatted string showing movie information
    // Format: "Title (Year) - Directed by Director"
    // Research: String formatting with struct field access
    let mut format_string = String::new();
    format_string = format!(
        "{} ({}) - Directed by {}",
        _movie.title, _movie.year, _movie.director
    );
    format_string
}

fn compare_movies(_movie1: &Movie, _movie2: &Movie) -> bool {
    // TODO: Return true if both movies have the same title and director
    // Research: String comparison methods in Rust
    _movie1.title == _movie2.title && _movie1.director == _movie2.director
}

fn main() {
    println!("=== Movie Struct Construction ===");

    // Test your implementations
    let mut movie1 = create_movie("The Shawshank Redemption", "Frank Darabont", 1994);
    println!("Created movie: {}", format_movie_display(&movie1));

    update_movie_year(&mut movie1, 1995);
    println!("Updated year: {}", format_movie_display(&movie1));

    let movie2 = create_movie("The Godfather", "Francis Ford Coppola", 1972);
    let movie3 = create_movie("The Godfather", "Francis Ford Coppola", 1974);

    println!("Movies 1 and 2 same? {}", compare_movies(&movie1, &movie2));
    println!("Movies 2 and 3 same? {}", compare_movies(&movie2, &movie3));
}
