use std::fmt;

#[derive(Debug)]
enum NetworkError {
    Timeout,
    ConnectionRefused,
    InvalidUrl,
}

impl fmt::Display for NetworkError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            NetworkError::Timeout => write!(f, "Request timed out"),
            NetworkError::ConnectionRefused => write!(f, "Connection refused"),
            NetworkError::InvalidUrl => write!(f, "Invalid URL"),
        }
    }
}

fn connect(url: &str) -> Result<String, NetworkError> {
    if !url.starts_with("http") {
        return Err(NetworkError::InvalidUrl);
    }

    if url.contains("slow") {
        return Err(NetworkError::Timeout);
    }

    if url.contains("blocked") {
        return Err(NetworkError::ConnectionRefused);
    }

    Ok("Connected!".to_string())
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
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
