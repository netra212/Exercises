#[cfg(test)]
mod setup;

use std::fmt;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

#[derive(Debug)]
enum NetworkError {
    // TODO: Define three variants: Timeout, ConnectionRefused, InvalidUrl
    // Research: Enum variant syntax in Rust
    Timeout,
    ConnectionRefused,
    InvalidUrl,
}

impl fmt::Display for NetworkError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO: Implement Display trait to return user-friendly error messages
        // Research: Pattern matching in Display implementations
        match self {
            NetworkError::Timeout => write!(f, "Error"),
            NetworkError::ConnectionRefused => write!(f, "Error"),
            NetworkError::InvalidUrl => write!(f, "Error"),
        }
    }
}

fn connect(_url: &str) -> Result<String, NetworkError> {
    // TODO: Implement connect function that returns Result<String, NetworkError>
    // - Return Err(NetworkError::InvalidUrl) if URL doesn't start with "http"
    // - Return Err(NetworkError::Timeout) if URL contains "slow"
    // - Return Err(NetworkError::ConnectionRefused) if URL contains "blocked"
    // - Return Ok("Connected!".to_string()) for valid URLs
    // Research: String methods (starts_with, contains), Result type
    Ok(String::new())
}

fn main() {
    println!("=== Network Error Handling ===");

    // Test your implementations
    match connect("www.example.com") {
        Ok(msg) => println!("✓ {}", msg),
        Err(err) => println!("✗ {}", err),
    }

    match connect("https://slow-server.com") {
        Ok(msg) => println!("✓ {}", msg),
        Err(err) => println!("✗ {}", err),
    }

    match connect("https://blocked-site.com") {
        Ok(msg) => println!("✓ {}", msg),
        Err(err) => println!("✗ {}", err),
    }

    match connect("https://example.com") {
        Ok(msg) => println!("✓ {}", msg),
        Err(err) => println!("✗ {}", err),
    }
}
