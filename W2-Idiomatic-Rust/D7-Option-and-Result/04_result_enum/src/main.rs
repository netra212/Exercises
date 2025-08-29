#[cfg(test)]
mod setup;

#[derive(Debug, PartialEq)]
enum MyResult<T, E> {
    Ok(T),
    Err(E),
}

fn create_success(value: i32) -> MyResult<i32, String> {
    // TODO: Create a successful result containing the given value
    // Research: How to construct Result enum variants
    MyResult::Err("placeholder".to_string())
}

fn validate_age(age: i32) -> MyResult<i32, String> {
    // TODO: Validate age is between 0 and 120, return appropriate error message
    // Research: Result enum for validation with custom error messages
    MyResult::Err("placeholder".to_string())
}

fn parse_number(input: &str) -> MyResult<i32, String> {
    // TODO: Parse string to number, return error if invalid
    // Research: Combining string parsing with Result enum
    MyResult::Err("placeholder".to_string())
}

fn divide_numbers(a: i32, b: i32) -> MyResult<i32, String> {
    // TODO: Divide a by b, return error if b is zero
    // Research: Error handling for mathematical operations
    MyResult::Err("placeholder".to_string())
}

fn main() {
    println!("=== Custom Result Enum Practice ===");

    // Test your implementations
    println!("Success(42): {:?}", create_success(42));

    println!("Valid age 25: {:?}", validate_age(25));
    println!("Invalid age -5: {:?}", validate_age(-5));
    println!("Invalid age 150: {:?}", validate_age(150));

    println!("Parse '123': {:?}", parse_number("123"));
    println!("Parse 'abc': {:?}", parse_number("abc"));

    println!("Divide 10/2: {:?}", divide_numbers(10, 2));
    println!("Divide 10/0: {:?}", divide_numbers(10, 0));
}
