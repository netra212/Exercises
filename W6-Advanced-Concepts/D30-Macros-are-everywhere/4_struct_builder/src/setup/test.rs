#[test]
fn test_struct_definition() {
    let source_code = get_source_code();
    let has_struct = source_code.contains("struct Config");
    assert!(has_struct, "config! macro should define a Config struct");

    let has_fields = source_code.contains("$(pub $key: String,)*");
    assert!(has_fields, "config! macro should use repetition to define struct fields");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::create_config;
        let result = create_config();
        assert!(result.contains("host"), "Config should have host field");
        assert!(result.contains("port"), "Config should have port field");
        assert!(result.contains("database"), "Config should have database field");
    }
}

#[test]
fn test_struct_initialization() {
    let source_code = get_source_code();
    let has_init = source_code.contains("$($key: $value.to_string(),)*");
    assert!(has_init, "config! macro should use repetition to initialize struct fields");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::create_config;
        let result = create_config();
        assert!(result.contains("localhost"), "Config should contain the host value");
        assert!(result.contains("8080"), "Config should contain the port value");
        assert!(result.contains("myapp_db"), "Config should contain the database value");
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
