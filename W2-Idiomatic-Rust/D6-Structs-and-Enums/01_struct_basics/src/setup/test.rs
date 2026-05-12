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
    let movie = crate::setup::solution::create_movie("Inception", "Christopher Nolan", 2010);

    #[cfg(not(all(feature = "solution", solution_exists)))]
    let movie = crate::create_movie("Inception", "Christopher Nolan", 2010);

    assert_eq!(movie.title, "Inception");
    assert_eq!(movie.director, "Christopher Nolan");
    assert_eq!(movie.year, 2010);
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
    let formatted = {
        use crate::setup::solution::{create_movie, format_movie_display};
        let movie = create_movie("Pulp Fiction", "Quentin Tarantino", 1994);
        format_movie_display(&movie)
    };

    #[cfg(not(all(feature = "solution", solution_exists)))]
    let formatted = {
        let movie = crate::create_movie("Pulp Fiction", "Quentin Tarantino", 1994);
        crate::format_movie_display(&movie)
    };

    assert!(formatted.contains("Pulp Fiction"), "formatted string should contain the title");
    assert!(formatted.contains("1994"), "formatted string should contain the year");
    assert!(formatted.contains("Quentin Tarantino"), "formatted string should contain the director");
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
    let (same, different) = {
        use crate::setup::solution::{create_movie, compare_movies};
        let m1 = create_movie("The Matrix", "The Wachowskis", 1999);
        let m2 = create_movie("The Matrix", "The Wachowskis", 2000);
        let m3 = create_movie("Inception", "Christopher Nolan", 2010);
        (compare_movies(&m1, &m2), compare_movies(&m1, &m3))
    };

    #[cfg(not(all(feature = "solution", solution_exists)))]
    let (same, different) = {
        let m1 = crate::create_movie("The Matrix", "The Wachowskis", 1999);
        let m2 = crate::create_movie("The Matrix", "The Wachowskis", 2000);
        let m3 = crate::create_movie("Inception", "Christopher Nolan", 2010);
        (crate::compare_movies(&m1, &m2), crate::compare_movies(&m1, &m3))
    };

    assert!(same, "Movies with same title and director should be equal");
    assert!(!different, "Movies with different title/director should not be equal");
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
