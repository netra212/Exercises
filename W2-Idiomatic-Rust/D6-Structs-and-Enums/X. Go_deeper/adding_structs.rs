mod adding_structs_models;

use adding_structs_models::{GroceryBill, GroceryItem, Person};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


pub fn main() {
    adding_structs_marriage();
    println!();
    adding_structs_grocery_bill();
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


// 1. Marriage
fn adding_structs_marriage() {
    let person1 = Person {
        first_name: "Trevor".into(),
        last_name: "Sullivan".into(),
    };
    let person2 = Person {
        first_name: "Jane".into(),
        last_name: "Doe".into(),
    };

    let marriage = person1 + person2;
    // └──> 💁 impl Add for Person

    println!(
        "👨 {} got married to 👩 {} on 📆 {}",
        marriage.husband.first_name, marriage.wife.first_name, marriage.date
    );
}

// 2. Greocery
fn adding_structs_grocery_bill() {
    let mut mut_new_bill = GroceryBill {
        items: vec![],
        tax_rate: 2.7,
    };

    let carrots = GroceryItem {
        name: "🥕 Carrots".into(),
        price: 2.2,
    };
    let cheese = GroceryItem {
        name: "🧀 Cheese".into(),
        price: 3.4,
    };

    mut_new_bill = mut_new_bill + carrots + cheese;
    // └──> 💁 impl Add<GroceryItem> for GroceryBill {...}

    println!("🧮 Total: ${}", mut_new_bill.calculate_total());
}
