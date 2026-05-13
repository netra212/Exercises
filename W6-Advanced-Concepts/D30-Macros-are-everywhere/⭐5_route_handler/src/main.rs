macro_rules! route {
    (GET $path:expr => $handler:expr) => {
        println!("Registering GET {} -> handler", $path);
        // In real app: router.get($path, $handler)
    };
    (POST $path:expr => $handler:expr) => {
        println!("Registering POST {} -> handler", $path);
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
