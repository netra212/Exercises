#[test]
fn test_struct_definition() {
    let source_code = get_source_code();
    let has_struct = source_code.contains("struct ServerConfig");
    assert!(has_struct, "server_config! macro should define a ServerConfig struct");

    let has_fields = source_code.contains("$(pub $key: String,)*");
    assert!(has_fields, "server_config! macro should use repetition to define struct fields");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::create_server;
        let result = create_server();
        assert!(result.contains("hostname"), "ServerConfig should have hostname field");
        assert!(result.contains("port"), "ServerConfig should have port field");
        assert!(result.contains("protocol"), "ServerConfig should have protocol field");
    }
}

#[test]
fn test_struct_initialization() {
    let source_code = get_source_code();
    let has_init = source_code.contains("$($key: $value.to_string(),)*");
    assert!(has_init, "server_config! macro should use repetition to initialize struct fields");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::create_server;
        let result = create_server();
        assert!(result.contains("api.example.com"), "ServerConfig should contain the hostname value");
        assert!(result.contains("443"), "ServerConfig should contain the port value");
        assert!(result.contains("https"), "ServerConfig should contain the protocol value");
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
