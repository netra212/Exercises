#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_stack_plates_declaration() {
    let source_code = get_source_code();
    let has_plate1 = source_code.contains("let plate1 = 1;");
    let has_plate2 = source_code.contains("let plate2 = 2;");
    let has_plate3 = source_code.contains("let plate3 = 3;");
    assert!(
        has_plate1 && has_plate2 && has_plate3,
        "Should declare stack-allocated plates: 'let plate1 = 1;', 'let plate2 = 2;', 'let plate3 = 3;'"
    );
}

#[test]
fn test_heap_order1_declaration() {
    let source_code = get_source_code();
    let has_correct_order = source_code.contains(r#"String::from("Vegan Burger with custom sauce")"#);
    assert!(
        has_correct_order,
        "Should declare heap-allocated order1: 'String::from(\"Vegan Burger with custom sauce\")'"
    );
}

#[test]
fn test_heap_order2_declaration() {
    let source_code = get_source_code();
    let has_correct_vec = source_code.contains(r#"vec!["Gluten-free bun", "No onions", "Extra lettuce"]"#);
    assert!(
        has_correct_vec,
        "Should declare heap-allocated order2: 'vec![\"Gluten-free bun\", \"No onions\", \"Extra lettuce\"]'"
    );
}

#[test]
fn test_serve_function_signature() {
    let source_code = get_source_code();
    let has_correct_signature = source_code.contains("fn serve(order: &String)");
    assert!(
        has_correct_signature,
        "Should have serve function with borrowed String: 'fn serve(order: &String)'"
    );
}

#[test]
fn test_prepare_special_function_signature() {
    let source_code = get_source_code();
    let has_correct_signature = source_code.contains("fn prepare_special(instructions: &Vec<&str>)");
    assert!(
        has_correct_signature,
        "Should have prepare_special function with borrowed Vec: 'fn prepare_special(instructions: &Vec<&str>)'"
    );
}

#[test]
fn test_serve_function_call() {
    let source_code = get_source_code();
    let has_correct_call = source_code.contains("serve(&order1)");
    assert!(
        has_correct_call,
        "Should call serve with borrowed order1: 'serve(&order1)'"
    );
}

#[test]
fn test_prepare_special_function_call() {
    let source_code = get_source_code();
    let has_correct_call = source_code.contains("prepare_special(&order2)");
    assert!(
        has_correct_call,
        "Should call prepare_special with borrowed order2: 'prepare_special(&order2)'"
    );
}

fn get_source_code() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../main.rs")
    }
}
