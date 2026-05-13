macro_rules! config {
    ($($key:ident : $value:expr),*) => {{
        #[derive(Debug)]
        struct Config {
            $(pub $key: String,)*
        }
        Config {
            $($key: $value.to_string(),)*
        }
    }};
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    let app_config = config! {
        host: "localhost",
        port: "8080",
        database: "myapp_db"
    };

    println!("{:?}", app_config);
    // Config { host: "localhost", port: "8080", database: "myapp_db" }
}
