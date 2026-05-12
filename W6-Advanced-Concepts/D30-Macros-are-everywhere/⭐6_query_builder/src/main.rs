macro_rules! select {
    ($table:expr) => {
        format!("SELECT * FROM {}", $table)
    };
    ($table:expr, where $condition:expr) => {
        format!("SELECT * FROM {} WHERE {}", $table, $condition)
    };
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    let query1 = select!("users");
    let query2 = select!("users", where "age > 18");

    println!("{}", query1); // SELECT * FROM users
    println!("{}", query2); // SELECT * FROM users WHERE age > 18
}
