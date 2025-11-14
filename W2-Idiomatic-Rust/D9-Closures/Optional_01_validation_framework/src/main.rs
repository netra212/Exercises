#[cfg(test)]
mod setup;

mod calculator;

use calculator::{apply_operation, apply_to_each, filter_numbers};
use std::io::{self, Write};

/* ========================================================== */
/*                      🦀 MAIN 🦀                            */
/* ========================================================== */

fn main() {
    println!("=== Closure Calculator ===\n");

    loop {
        println!("\nWhat would you like to do?");
        println!("1. Basic operations (add, subtract, multiply, divide)");
        println!("2. Transform numbers (double, square, negate)");
        println!("3. Filter numbers (even, odd, positive)");
        println!("4. Exit");
        print!("> ");
        io::stdout().flush().unwrap();

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();
        let choice = choice.trim();

        match choice {
            "1" => basic_operations(),
            "2" => transform_numbers(),
            "3" => filter_numbers_demo(),
            "4" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice. Please try again."),
        }
    }
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

fn basic_operations() {
    println!("\n=== Basic Operations ===");

    let a = 10;
    let b = 5;

    // Using closures for different operations
    let add = |x, y| x + y;
    let subtract = |x, y| x - y;
    let multiply = |x, y| x * y;
    let divide = |x, y| x / y;

    println!("{} + {} = {}", a, b, apply_operation(a, b, add));
    println!("{} - {} = {}", a, b, apply_operation(a, b, subtract));
    println!("{} * {} = {}", a, b, apply_operation(a, b, multiply));
    println!("{} / {} = {}", a, b, apply_operation(a, b, divide));
}

fn transform_numbers() {
    println!("\n=== Transform Numbers ===");

    let numbers = vec![1, 2, 3, 4, 5];
    println!("Original: {:?}", numbers);

    // Double each number
    let doubled = apply_to_each(numbers.clone(), |n| n * 2);
    println!("Doubled: {:?}", doubled);

    // Square each number
    let squared = apply_to_each(numbers.clone(), |n| n * n);
    println!("Squared: {:?}", squared);

    // Negate each number
    let negated = apply_to_each(numbers.clone(), |n| -n);
    println!("Negated: {:?}", negated);
}

fn filter_numbers_demo() {
    println!("\n=== Filter Numbers ===");

    let numbers = vec![-5, -2, 0, 3, 8, 12, 15, 20];
    println!("Original: {:?}", numbers);

    // Filter even numbers
    let even = filter_numbers(numbers.clone(), |n| n % 2 == 0);
    println!("Even numbers: {:?}", even);

    // Filter odd numbers
    let odd = filter_numbers(numbers.clone(), |n| n % 2 != 0);
    println!("Odd numbers: {:?}", odd);

    // Filter positive numbers
    let positive = filter_numbers(numbers.clone(), |n| *n > 0);
    println!("Positive numbers: {:?}", positive);

    // Filter numbers greater than 10
    let greater_than_10 = filter_numbers(numbers.clone(), |n| *n > 10);
    println!("Greater than 10: {:?}", greater_than_10);
}
