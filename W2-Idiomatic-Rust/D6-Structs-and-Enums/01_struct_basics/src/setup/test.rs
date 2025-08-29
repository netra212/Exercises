#[test]
fn test_create_movie_uses_struct_instantiation() {
    let source_code = get_source_code();
    let has_title_field = source_code.contains("title:");
    let has_director_field = source_code.contains("director:");
    let has_year_field = source_code.contains("year:");
    assert!(has_title_field && has_director_field && has_year_field,
            "create_movie should use proper struct instantiation with all fields");
}

#[test]
fn test_create_movie_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::create_movie;
        let movie = create_movie("Inception", "Christopher Nolan", 2010);
        assert_eq!(movie.title, "Inception");
        assert_eq!(movie.director, "Christopher Nolan");
        assert_eq!(movie.year, 2010);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::create_movie;
        let movie = create_movie("Inception", "Christopher Nolan", 2010);
        // Check that struct fields exist and are accessible
        let _ = &movie.title;
        let _ = &movie.director;
        let _ = &movie.year;
    }
}

#[test]
fn test_update_movie_year_uses_field_assignment() {
    let source_code = get_source_code();
    let has_field_assignment = source_code.contains("movie.year") || source_code.contains(".year =");
    assert!(has_field_assignment, "update_movie_year should use field assignment to modify the year");
}

#[test]
fn test_format_movie_display_uses_string_formatting() {
    let source_code = get_source_code();
    let has_format = source_code.contains("format!") || source_code.contains("&format");
    assert!(has_format, "format_movie_display should use format! macro for string formatting");
}

#[test]
fn test_format_movie_display_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::{create_movie, format_movie_display};
        let movie = create_movie("Pulp Fiction", "Quentin Tarantino", 1994);
        let formatted = format_movie_display(&movie);
        assert!(formatted.contains("Pulp Fiction"));
        assert!(formatted.contains("1994"));
        assert!(formatted.contains("Quentin Tarantino"));
    }
}

#[test]
fn test_compare_movies_uses_string_comparison() {
    let source_code = get_source_code();
    let has_title_comparison = source_code.contains("movie1.title") && source_code.contains("movie2.title");
    let has_director_comparison = source_code.contains("movie1.director") && source_code.contains("movie2.director");
    assert!(has_title_comparison && has_director_comparison,
            "compare_movies should compare both title and director fields");
}

#[test]
fn test_compare_movies_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::{create_movie, compare_movies};
        let movie1 = create_movie("The Matrix", "The Wachowskis", 1999);
        let movie2 = create_movie("The Matrix", "The Wachowskis", 2000);
        let movie3 = create_movie("Inception", "Christopher Nolan", 2010);

        assert!(compare_movies(&movie1, &movie2), "Movies with same title and director should be equal");
        assert!(!compare_movies(&movie1, &movie3), "Movies with different title/director should not be equal");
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