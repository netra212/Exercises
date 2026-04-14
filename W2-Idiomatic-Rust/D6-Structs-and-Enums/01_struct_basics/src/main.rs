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
    Movie {
        title: String::new(),
        director: String::new(),
        year: 0,
    }
}

fn update_movie_year(_movie: &mut Movie, _new_year: i32) {
    // TODO: Update the year field of the given movie
}

fn format_movie_display(_movie: &Movie) -> String {
    // TODO: Create a formatted string showing movie information
    String::new()
}

fn compare_movies(_movie1: &Movie, _movie2: &Movie) -> bool {
    // TODO: Return true if both movies have the same title and director
    false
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// create_movie:
//   - Each field needs to be initialized; think about how to convert &str to String
//   - Look up: struct initialization syntax, String::from() or .to_string()
//
// update_movie_year:
//   - You have a mutable reference — you can assign directly to its fields
//   - Look up: mutable references, field assignment
//
// format_movie_display:
//   - Use format!() macro with {} placeholders for each field
//   - The expected format is "Title (Year) - Directed by Director"
//   - Look up: format!(), struct field access
//
// compare_movies:
//   - Compare two String fields for equality using ==
//   - Look up: String equality, && operator