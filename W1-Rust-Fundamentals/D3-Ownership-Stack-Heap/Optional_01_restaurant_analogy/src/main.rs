#[cfg(test)]
mod setup;

fn main() {
    // 🍽️ Stack: clean plates (fixed-size, predictable)
    // TODO: Declare three plate variables using i32 type
    // Research: How are primitive types like i32 stored in memory?
    let plate1 = 0; // Replace 0 with plate ID 1
    let plate2 = 0; // Replace 0 with plate ID 2
    let plate3 = 0; // Replace 0 with plate ID 3

    println!("Stack of plates ready: {}, {}, {}", plate1, plate2, plate3);

    // 🥗 Heap: custom customer orders (dynamic size, not known ahead of time)
    // TODO: Create a heap-allocated String for order1
    // Research: Why does String need heap allocation but i32 doesn't?
    let order1 = String::from("PLACEHOLDER_ORDER");

    // TODO: Create a heap-allocated Vec for order2
    // Research: What makes Vec a heap-allocated data structure?
    let order2 = vec!["PLACEHOLDER_INSTRUCTION"];

    serve(&order1);
    prepare_special(&order2);

    println!("\nMeal completed. Stack plates can be reused.");
    println!("Heap orders dropped after scope ends.");
}

// TODO: Implement the serve function that borrows a String
// Research: Why do we use &String instead of String as parameter?
fn serve(order: &String) {
    println!("Serving order: {}", order);
}

// TODO: Implement the prepare_special function that borrows a Vec
// Research: What does &Vec<&str> mean and why do we need the & before Vec?
fn prepare_special(instructions: &Vec<&str>) {
    println!("Preparing special meal:");
    for step in instructions {
        println!("- {}", step);
    }
}
