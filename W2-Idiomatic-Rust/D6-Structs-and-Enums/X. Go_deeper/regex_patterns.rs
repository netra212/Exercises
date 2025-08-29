use regex::Regex;

pub fn main() {
    regex_with_find();
    println!("---------------");
    regew_with_find_v2();
    println!("---------------");
    regex_with_captures_group_get();
    println!("---------------");
    regex_with_captures_group_name();
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


// 1. FIND
fn regex_with_find() {
    let my_pattern = "[A-Z]{1}[a-z]{1,8}";
    let input_text = "Trevor went to the store";

    let regex_result = Regex::new(my_pattern);

    if regex_result.is_err() {
        panic!("Error: {}", regex_result.err().unwrap());
    }

    let match_result = regex_result.unwrap().find(input_text);

    if let Some(my_match) = match_result {
        println!("Who went to the store? ----> {}", my_match.as_str());
    }
}

// 2. FIND V2
fn regew_with_find_v2() {
    // 💁 PARENTHESIS TO DEFINE GROUPS
    let my_pattern = r"([A-Z]{1}[a-z]{2,8})\|([A-Z]{1}[a-z]{2,8})\|([0-9]{4})";
    let input_text = "Trevor|Sullivan|2023";

    let regex_result = Regex::new(my_pattern);

    if regex_result.is_err() {
        panic!("Error: {}", regex_result.err().unwrap());
    }

    let match_result = regex_result.unwrap().find(input_text);

    if let Some(my_match) = match_result {
        println!("{}", my_match.as_str());
    }
}

// 3. CAPTURE GROUP (get)
fn regex_with_captures_group_get() {
    // 💁 PARENTHESIS TO DEFINE GROUPS
    let my_pattern = r"([A-Z]{1}[a-z]{2,8})\|([A-Z]{1}[a-z]{2,8})\|([0-9]{4})";
    let input_text = "Trevor|Sullivan|2023";

    let regex_result = Regex::new(my_pattern);

    if regex_result.is_err() {
        panic!("Error: {}", regex_result.err().unwrap());
    }

    let match_result = regex_result.unwrap().captures(input_text);

    if let Some(captures) = match_result {
        println!(
            "1 = {} // 2 = {} // 3 = {}",
            captures.get(1).unwrap().as_str(),
            captures.get(2).unwrap().as_str(),
            captures.get(3).unwrap().as_str()
        );
    }
}

// 4. CAPTURE GROUP (name)
fn regex_with_captures_group_name() {
    // 💁 PARENTHESIS TO DEFINE GROUPS
    const MY_PATTERN: &str =
        r"(?<FirstName>[A-Z]{1}[a-z]{2,8})\|(?<LastName>[A-Z]{1}[a-z]{2,8})\|(?<Year>[0-9]{4})";
    const INPUT_TEXT: &str = "Trevor|Sullivan|2023";

    let regex_result = Regex::new(MY_PATTERN);

    if regex_result.is_err() {
        panic!("Error: {}", regex_result.err().unwrap());
    }

    let match_result = regex_result.unwrap().captures(INPUT_TEXT);

    if let Some(captures) = match_result {
        println!(
            "1 = {} // 2 = {} // 3 = {}",
            captures.name("FirstName").unwrap().as_str(),
            captures.name("LastName").unwrap().as_str(),
            captures.name("Year").unwrap().as_str()
        );
    }
}
