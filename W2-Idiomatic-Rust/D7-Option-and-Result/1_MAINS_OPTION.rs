fn main() {
    _0_generic_types();
    _1_option_expect();
    _2_option_get_array();
    _3_option_your_own_enum();
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


fn _0_generic_types() {
    println!("{}", echo::<i32>(5));
    println!("{}", echo::<i8>(5));
    println!("{}", echo::<u32>(5));
    println!("{}", echo::<f64>(13.14));
    println!("{}", echo("hello"));
    println!("{}", echo(String::from("hello")));
    println!("{}", echo(true));
}

fn echo<T>(value: T) -> T {
    value
}

fn echo_i32(value: i32) -> i32 {
    value
}

fn echo_bool(value: bool) -> bool {
    value
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


fn _1_option_expect() {
    let maybe_number = Some(10);

    println!("Unwrap: {}", maybe_number.unwrap());
    println!("Expect: {}", maybe_number.expect("Expected a number"));

    let none_value: Option<i32> = None;
    // println!("Unwrap on None: {}", none_value.unwrap()); // ❌
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


// ---------- EXERCICE 2 ---------- //

fn _2_option_get_array() {
    let books = ["The Little Prince", "1984", "The Hobbit"];

    let third_book = books.get(2);
    println!("Third book: {third_book:?}"); // Some("The Hobbit")

    let nonexistent_book = books.get(200);
    println!("Book at index 200: {nonexistent_book:?}"); // None
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


#[derive(Debug)]
enum MyOption<T> {
    Some(T),
    None,
}

fn double_number(number: MyOption<i32>) -> MyOption<i32> {
    match number {
        MyOption::Some(value) => MyOption::Some(value * 2),
        MyOption::None => MyOption::None,
    }
}

fn _3_option_your_own_enum() {
    let num1 = MyOption::Some(5);
    let num2 = MyOption::None;

    println!("Double Some(5): {:?}", double_number(num1));
    println!("Double None: {:?}", double_number(num2));
}
