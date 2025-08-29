use std::fmt::{Display, Formatter, Result};

struct Person {
    name: String,
    age: u32,
}

//
impl Display for Person {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{} is {} years old", self.name, self.age)
    }
}

#[allow(dead_code)]
#[derive(Debug)]
struct Car {
    make: String,
    model: String,
    year: u32,
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


pub fn main() {
    with_display();
    // └─> USERS  ({} is  {}, xxxx, yyyy)
    println!();
    with_debug();
    // └─> DEV (Car { make: "Toyota", model: "Corolla", year: 2021 })
}

//

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


fn with_display() {
    println!("1️⃣ with_display");

    let person = Person {
        name: "Alice".into(),
        age: 30,
    };
    // Using {} because Person implements Display
    println!("{}", person); // Output: Alice is 30 years old
}

fn with_debug() {
    println!("2️⃣ with_debug");

    let car = Car {
        make: "Toyota".into(),
        model: "Corolla".into(),
        year: 2021,
    };
    // Using {:?} because Car implements Debug
    println!("{:?}", car); // Output: Car { make: "Toyota", model: "Corolla", year: 2021 }
}
