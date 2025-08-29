use W6_D27_04_test_benchmark::{vec_without_capacity, vec_with_capacity};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    let n = 1000;

    let vec1 = vec_without_capacity(n);
    println!("Without capacity: created vector of {} elements", vec1.len());

    let vec2 = vec_with_capacity(n);
    println!("With capacity: created vector of {} elements", vec2.len());

    println!("\nRun `cargo bench` to see the benchmark results!");
    println!("Hint: vec_with_capacity should be faster!");
}
