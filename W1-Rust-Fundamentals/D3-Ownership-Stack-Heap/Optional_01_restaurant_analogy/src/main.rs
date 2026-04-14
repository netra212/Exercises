#[cfg(test)]
mod setup;

fn main() {
    // 🍽️ Stack: clean plates (fixed-size, predictable)
    // TODO: Declare three plate variables with IDs 1, 2, 3
    let plate1 = 0; // Replace 0 with plate ID 1
    let plate2 = 0; // Replace 0 with plate ID 2
    let plate3 = 0; // Replace 0 with plate ID 3

    println!("Stack of plates ready: {}, {}, {}", plate1, plate2, plate3);

    // 🥗 Heap: custom customer orders (dynamic size, not known ahead of time)
    // TODO: Create a heap-allocated String for order1
    let order1 = String::from("PLACEHOLDER_ORDER");

    // TODO: Create a heap-allocated Vec for order2
    let order2 = vec!["PLACEHOLDER_INSTRUCTION"];

    serve(&order1);
    prepare_special(&order2);

    println!("\nMeal completed. Stack plates can be reused.");
    println!("Heap orders dropped after scope ends.");
}

// TODO: Implement serve — borrow a String and print the order
fn serve(order: &String) {
    println!("Serving order: {}", order);
}

// TODO: Implement prepare_special — borrow a Vec<&str> and print each step
fn prepare_special(instructions: &Vec<&str>) {
    println!("Preparing special meal:");
    for step in instructions {
        println!("- {}", step);
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// plate variables:
//   - i32 is stack-allocated; its size is known at compile time
//   - Look up: primitive types, stack vs heap
//
// serve / prepare_special:
//   - The `&` prefix borrows the value without moving ownership
//   - Look up: references, borrowing, &String vs &str
