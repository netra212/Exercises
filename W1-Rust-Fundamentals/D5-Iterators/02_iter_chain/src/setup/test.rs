#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_combine_celestial_bodies_functionality() {
    let source_code = get_source_code();
    let has_chain_usage = source_code.contains(".chain(");
    assert!(has_chain_usage, "combine_celestial_bodies should use .chain() method to combine iterators");
}

#[test]
fn test_combine_celestial_bodies_returns_correct_data() {
    let planets = ["Mercury", "Venus"];
    let moons = ["Luna", "Phobos"];

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::combine_celestial_bodies;
        let result = combine_celestial_bodies(&planets, &moons);
        assert_eq!(result.len(), 4);
        assert_eq!(result, vec!["Mercury".to_string(), "Venus".to_string(), "Luna".to_string(), "Phobos".to_string()]);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::combine_celestial_bodies;
        let result = combine_celestial_bodies(&planets, &moons);
        assert_eq!(result.len(), 4, "combine_celestial_bodies should return all elements from both arrays");
        assert!(result.contains(&"Mercury".to_string()), "Result should contain planets");
        assert!(result.contains(&"Luna".to_string()), "Result should contain moons");
    }
}

#[test]
fn test_count_total_objects_uses_iterator_methods() {
    let source_code = get_source_code();
    let has_chain = source_code.contains(".chain(");
    let has_count = source_code.contains(".count()");
    assert!(has_chain && has_count, "count_total_objects should use .chain() and .count() methods");
}

#[test]
fn test_find_first_planet_or_moon_uses_chain_and_next() {
    let source_code = get_source_code();
    let has_chain = source_code.contains(".chain(");
    let has_next = source_code.contains(".next()");
    assert!(has_chain && has_next, "find_first_planet_or_moon should use .chain() and .next() methods");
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