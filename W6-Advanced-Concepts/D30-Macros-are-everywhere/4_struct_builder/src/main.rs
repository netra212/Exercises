#[cfg(test)]
mod setup;

macro_rules! config {
    ($($key:ident : $value:expr),*) => {{
        #[derive(Debug)]
        struct Config {
            // TODO: Use macro repetition to define struct fields
            // Research: How to use $($key: String,)* to create fields dynamically
        }
        Config {
            // TODO: Use macro repetition to initialize struct fields
            // Research: How to use $($key: $value.to_string(),)* to set field values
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
