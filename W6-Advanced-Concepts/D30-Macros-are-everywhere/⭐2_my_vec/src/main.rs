macro_rules! my_vec {
    ($($element:expr),*) => {{
        let mut v = Vec::new();
        $(v.push($element);)*
        v
    }};
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    let numbers = my_vec![1, 2, 3, 4, 5];
    println!("{:?}", numbers); // [1, 2, 3, 4, 5]
}
