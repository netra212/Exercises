#[cfg(test)]
mod setup;

use std::fmt::{Debug, Display};

#[derive(Debug, Clone, PartialEq)]
pub struct Employee {
    pub name: String,
    pub id: u32,
    pub department: String,
}

impl Display for Employee {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Employee: {} (ID: {}, Dept: {})", self.name, self.id, self.department)
    }
}

fn process_and_display<T>(item: T) -> T
where
    T: Debug + Display + Clone
{
    // TODO: Print item using both Debug and Display, then return a clone
    // Research: Where clauses for complex trait bounds
    item
}

fn compare_complex_types<T, U>(first: T, second: U) -> bool
where
    T: Debug + Display + PartialEq<U>,
    U: Debug + Display
{
    // TODO: Compare two different types and display the comparison process
    // Research: Where clauses with multiple type parameters and cross-type comparison
    false
}

fn analyze_collection<T>(items: Vec<T>) -> (usize, Option<T>)
where
    T: Debug + Clone + PartialEq
{
    // TODO: Analyze a collection, print details, find duplicates, return count and first duplicate
    // Research: Complex where clauses with collection processing
    (items.len(), None)
}

fn transform_and_validate<T, F, R>(item: T, transformer: F) -> Option<R>
where
    T: Debug + Clone,
    F: Fn(T) -> R,
    R: Debug + PartialEq<T>
{
    // TODO: Transform an item using a closure and validate the transformation
    // Research: Where clauses with function parameters and complex relationships
    None
}

fn main() {
    println!("=== Complex Where Clauses ===");

    let emp1 = Employee { name: "Alice".to_string(), id: 101, department: "Engineering".to_string() };
    let emp2 = Employee { name: "Bob".to_string(), id: 102, department: "Marketing".to_string() };
    let emp3 = Employee { name: "Charlie".to_string(), id: 101, department: "Sales".to_string() };

    // Test process_and_display
    let processed = process_and_display(emp1.clone());

    // Test compare_complex_types
    compare_complex_types(emp1.clone(), emp3.clone());

    // Test analyze_collection
    let employees = vec![emp1.clone(), emp2.clone(), emp3.clone()];
    let (count, duplicate) = analyze_collection(employees);
    println!("Collection analysis: {} items, duplicate: {:?}", count, duplicate);

    // Test transform_and_validate
    let result: Option<i32> = transform_and_validate(42, |x| x);
    println!("Transformation result: {:?}", result);
}
