#[cfg(test)]
mod setup;

#[derive(Debug)]
enum MyOption<T> {
    Some(T),
    None,
}

fn find_index(list: &[i32], target: i32) -> MyOption<usize> {
    for (index, &value) in list.iter().enumerate() {
        if value == target {
            return MyOption::Some(index);
        }
    }
    MyOption::None
}

fn main() {
    let numbers = vec![10, 20, 30, 40, 50];

    let target1 = 30;
    let target2 = 25;

    let result1 = find_index(&numbers, target1);
    let result2 = find_index(&numbers, target2);

    match result1 {
        MyOption::Some(i) => println!("Found {} at index {}", target1, i),
        MyOption::None => println!("{} not found", target1),
    }

    match result2 {
        MyOption::Some(i) => println!("Found {} at index {}", target2, i),
        MyOption::None => println!("{} not found", target2),
    }
}
