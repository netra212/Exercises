#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_temperature_variable() {
    let source_code = get_source_code();
    let has_temperature = source_code.contains("let temperature = 20") && !source_code.contains("let temperature = 0");
    assert!(has_temperature, "Should create temperature variable with value 20, not 0 or placeholder");
}

#[test]
fn test_humidity_variable() {
    let source_code = get_source_code();
    let has_humidity = source_code.contains("let humidity = 65") && !source_code.contains("let humidity = 0");
    assert!(has_humidity, "Should create humidity variable with value 65, not 0 or placeholder");
}

#[test]
fn test_temperature_shadowing() {
    let source_code = get_source_code();
    let has_shadow = source_code.contains("let temperature = 25") && !source_code.contains("let temperature = 0");
    assert!(has_shadow, "Should shadow temperature with value 25 in inner block, not 0 or placeholder");
}

#[test]
fn test_print_statements() {
    let source_code = get_source_code();
    let has_room_temp_print = source_code.contains("Room temperature:");
    let has_sensor_print = source_code.contains("Sensor reading -");
    let has_back_print = source_code.contains("Back to room temperature:");
    assert!(has_room_temp_print, "Should print room temperature");
    assert!(has_sensor_print, "Should print sensor reading");
    assert!(has_back_print, "Should print back to room temperature");
}

#[test]
fn test_block_structure() {
    let source_code = get_source_code();
    let has_opening_brace = source_code.contains("{");
    let has_closing_brace = source_code.contains("}");
    assert!(has_opening_brace && has_closing_brace, "Should have proper block structure with braces");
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