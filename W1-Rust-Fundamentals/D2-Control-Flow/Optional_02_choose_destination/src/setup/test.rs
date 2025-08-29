#[cfg(feature = "solution")]
#[path = "solution_destination.rs"]
mod solution_destination;

#[cfg(feature = "solution")]
#[path = "solution_itinerary.rs"]
mod solution_itinerary;

#[cfg(feature = "solution")]
use solution_destination::Destination;
#[cfg(feature = "solution")]
use solution_itinerary::Itinerary;

#[cfg(not(feature = "solution"))]
use crate::destination::Destination;
#[cfg(not(feature = "solution"))]
use crate::itinerary::Itinerary;

#[test]
fn test_destination_available_true() {
    let destinations = ["paris", "rome", "barcelona", "amsterdam", "berlin"];
    for d in &destinations {
        assert!(Destination::is_available(d));
    }
}

#[test]
fn test_destination_available_false() {
    let not_destinations = ["tokyo", "new york", "london", "sydney"];
    for d in &not_destinations {
        assert!(!Destination::is_available(d));
    }
}

#[test]
fn test_destinations_to_s() {
    let list = Destination::all_to_string();
    for (destination, cost) in Destination::get_destinations().iter() {
        let line = format!("- {}: {}€", Destination::capitalize(destination), cost);
        assert!(list.contains(&line));
    }
}

#[test]
fn test_destination_struct() {
    let dest = Destination::new("paris", 250);
    assert_eq!(dest.name, "paris");
    assert_eq!(dest.cost, 250);
    assert_eq!(dest.display_name(), "Paris");
    assert_eq!(dest.to_string(), "Paris: 250€");

    let opt_dest = Destination::from_name("paris");
    assert!(opt_dest.is_some());
    let dest2 = opt_dest.unwrap();
    assert_eq!(dest2.name, "paris");
    assert_eq!(dest2.cost, 250);

    let none_dest = Destination::from_name("tokyo");
    assert!(none_dest.is_none());
}

#[test]
fn test_itinerary_struct() {
    let mut itinerary = Itinerary::new();
    assert!(itinerary.is_empty());

    itinerary.add_destination("paris");
    itinerary.add_destination("barcelona");
    itinerary.add_destination("berlin");

    assert!(!itinerary.is_empty());
    assert_eq!(itinerary.get_destinations().len(), 3);

    let s = itinerary.to_string();
    assert!(s.contains("paris"));
    assert!(s.contains("barcelona"));
    assert!(s.contains("berlin"));
    assert!(s.contains(" → "));

    let total = itinerary.total_cost(&Destination::get_destinations());
    assert_eq!(total, 250 + 220 + 200);
}

#[test]
fn test_destination_has_hashmap() {
    let source_code = get_destination_source();
    assert!(
        source_code.contains("HashMap"),
        "Should use HashMap to store destinations"
    );
    assert!(
        source_code.contains(r#""paris""#) && source_code.contains("250"),
        "Should have Paris with cost 250"
    );
}

#[test]
fn test_itinerary_has_vec() {
    let source_code = get_itinerary_source();
    assert!(
        source_code.contains("Vec<String>") || source_code.contains("Vec < String >"),
        "Should use Vec<String> to store destinations"
    );
}

#[test]
fn test_main_has_loop() {
    let source_code = get_main_source();
    assert!(
        source_code.contains("loop {"),
        "Should have a loop to get user input"
    );
}

fn get_destination_source() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution_destination.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../destination.rs")
    }
}

fn get_itinerary_source() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution_itinerary.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../itinerary.rs")
    }
}

fn get_main_source() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution_main.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../main.rs")
    }
}
