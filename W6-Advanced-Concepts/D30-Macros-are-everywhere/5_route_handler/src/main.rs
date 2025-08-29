#[cfg(test)]
mod setup;

macro_rules! route {
    // TODO: Implement the GET route handler
    // Research: How to match GET $path => $handler in a macro
    (GET $path:expr => $handler:expr) => {
        // TODO: Add println! statement here
    };
    // TODO: Implement the POST route handler
    // Research: How to match POST $path => $handler in a macro
    (POST $path:expr => $handler:expr) => {
        // TODO: Add println! statement here
    };
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    route!(GET "/users" => "get_users");
    route!(POST "/users" => "create_user");
    route!(GET "/products" => "get_products");
}
