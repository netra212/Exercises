#[cfg(test)]
mod setup;

macro_rules! server_config {
    ($($key:ident : $value:expr),*) => {{
        #[derive(Debug)]
        struct ServerConfig {
            // TODO: Use macro repetition to define struct fields
            // Research: How to use $($key: String,)* to create fields dynamically
        }
        ServerConfig {
            // TODO: Use macro repetition to initialize struct fields
            // Research: How to use $($key: $value.to_string(),)* to set field values
        }
    }};
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    let server = server_config! {
        hostname: "api.example.com",
        port: "443",
        protocol: "https"
    };

    println!("{:?}", server);
    // ServerConfig { hostname: "api.example.com", port: "443", protocol: "https" }
}
