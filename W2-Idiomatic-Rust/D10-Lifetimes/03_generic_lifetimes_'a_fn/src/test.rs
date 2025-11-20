use super::{choose_string, find_shorter_string};

#[test]
fn test_find_shorter_string() {
    let str1 = "hello";
    let str2 = "programming";
    let shorter = find_shorter_string(str1, str2);

    assert_eq!(shorter, "hello");
}

#[test]
fn test_find_shorter_string_first_longer() {
    let str1 = "programming";
    let str2 = "hi";
    let shorter = find_shorter_string(str1, str2);

    assert_eq!(shorter, "hi");
}

#[test]
fn test_find_shorter_string_empty() {
    let str1 = "";
    let str2 = "hello";
    let shorter = find_shorter_string(str1, str2);

    assert_eq!(shorter, "");
}

#[test]
fn test_choose_string_true() {
    let choice = choose_string(true, "first option", "second option");

    assert_eq!(choice, "first option");
}

#[test]
fn test_choose_string_false() {
    let choice = choose_string(false, "first option", "second option");

    assert_eq!(choice, "second option");
}
