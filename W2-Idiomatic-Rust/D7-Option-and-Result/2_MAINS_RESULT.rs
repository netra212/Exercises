fn main() {
    _1_result_basics();
    _2_result_divide();
    _3_result_read_file();
}

/* ========================================================== */
/*                     ✨ TYPES ✨                             */
/* ========================================================== */

#[derive(Debug)]
enum MyResult<T, E> {
    Ok(T),
    Err(E),
}

type MyError = &'static str;


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


fn _1_result_basics() {
    let a: MyResult<i32, MyError> = MyResult::Ok(42);
    let b: MyResult<i32, MyError> = MyResult::Err("something went wrong");

    println!("a = {a:?}");
    println!("b = {b:?}");
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


fn safe_divide(a: i32, b: i32) -> MyResult<i32, MyError> {
    if b == 0 {
        MyResult::Err("division by zero")
    } else {
        MyResult::Ok(a / b)
    }
}

fn _2_result_divide() {
    let result1 = safe_divide(10, 2); // valid
    let result2 = safe_divide(10, 0); // invalid

    println!("10 / 2 = {result1:?}");
    println!("10 / 0 = {result2:?}");
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


use std::io::Read;

fn read_file_contents(path: &str) -> MyResult<String, std::io::Error> {
    // Equivalent of `?`-style propagation, but done manually
    let mut file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) => return MyResult::Err(e),
    };

    let mut contents = String::new();
    if let Err(e) = file.read_to_string(&mut contents) {
        return MyResult::Err(e);
    }

    MyResult::Ok(contents)
}

fn _3_result_read_file() {
    match read_file_contents("example.txt") {
        MyResult::Ok(text) => println!("File contents:\n{text}"),
        MyResult::Err(e) => eprintln!("Error reading file: {e}"),
    }
}
