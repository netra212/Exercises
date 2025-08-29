#[test]
fn test_network_error_enum_variants() {
    let source_code = get_source_code();
    let has_timeout = source_code.contains("Timeout");
    let has_connection_refused = source_code.contains("ConnectionRefused");
    let has_invalid_url = source_code.contains("InvalidUrl");
    assert!(has_timeout && has_connection_refused && has_invalid_url,
            "NetworkError should have Timeout, ConnectionRefused, and InvalidUrl variants");
}

#[test]
fn test_display_implementation() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::NetworkError;
        let timeout = NetworkError::Timeout;
        let msg = format!("{}", timeout);
        assert!(msg.contains("timed out") || msg.contains("Timeout"),
                "Display should provide meaningful error message for Timeout");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_display_impl = source_code.contains("impl") && source_code.contains("Display");
        assert!(has_display_impl, "NetworkError should implement the Display trait");
    }
}

#[test]
fn test_connect_function() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::connect;

        let invalid = connect("www.example.com");
        assert!(invalid.is_err(), "Should return InvalidUrl error for URL without http");

        let timeout = connect("https://slow-server.com");
        assert!(timeout.is_err(), "Should return Timeout error for slow URL");

        let refused = connect("https://blocked-site.com");
        assert!(refused.is_err(), "Should return ConnectionRefused error for blocked URL");

        let success = connect("https://example.com");
        assert!(success.is_ok(), "Should succeed for valid URL");
        let msg = success.unwrap();
        assert!(msg.contains("Connected"), "Success message should contain 'Connected'");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::connect;
        let result = connect("www.example.com");
        let _ = result.is_err();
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
