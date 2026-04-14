#[cfg(test)]
mod setup;

macro_rules! server_config {
    ($($key:ident : $value:expr),*) => {{
        #[derive(Debug)]
        struct ServerConfig {
            // TODO: use $($key: String,)* repetition to declare all fields
        }
        ServerConfig {
            // TODO: use $($key: $value.to_string(),)* repetition to initialize all fields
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// server_config! macro:
//   - :ident captures an identifier (field name); use it in struct definition and initialization
//   - You can define a struct inside a macro expansion — it's just regular Rust code
//   - Look up: macro_rules! :ident fragment, struct inside macro, $(...),*
