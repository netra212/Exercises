#[cfg(test)]
mod setup;

#[derive(Debug, PartialEq)]
enum MyOption<T> {
    Some(T),
    None,
}

fn create_some_value(value: i32) -> MyOption<i32> {
    // TODO: Create a MyOption::Some containing the given value
    // Research: How to construct enum variants with data
    MyOption::None
}

fn double_if_some(option: MyOption<i32>) -> MyOption<i32> {
    // TODO: Double the value if Some, return None if None
    // Research: Pattern matching on custom enums
    MyOption::None
}

fn combine_options(opt1: MyOption<i32>, opt2: MyOption<i32>) -> MyOption<i32> {
    // TODO: Add the values if both are Some, return None otherwise
    // Research: Multiple pattern matching with custom enums
    MyOption::None
}

fn convert_to_string(option: MyOption<i32>) -> MyOption<String> {
    // TODO: Convert the integer to string if Some, preserve None
    // Research: Transforming data inside enum variants
    MyOption::None
}

fn main() {
    println!("=== Custom Option Enum Practice ===");

    // Test your implementations
    let some_5 = create_some_value(5);
    println!("Created: {:?}", some_5);

    let doubled = double_if_some(some_5);
    println!("Doubled: {:?}", doubled);

    let none_val = MyOption::None;
    let doubled_none = double_if_some(none_val);
    println!("Doubled None: {:?}", doubled_none);

    let combined = combine_options(create_some_value(3), create_some_value(7));
    println!("Combined 3 + 7: {:?}", combined);

    let combined_none = combine_options(create_some_value(3), MyOption::None);
    println!("Combined 3 + None: {:?}", combined_none);

    let as_string = convert_to_string(create_some_value(42));
    println!("As string: {:?}", as_string);
}
