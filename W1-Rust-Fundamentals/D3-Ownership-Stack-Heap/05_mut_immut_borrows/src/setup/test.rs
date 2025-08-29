#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_cart_has_correct_content() {
    let source_code = get_source_code();
    let has_correct_cart = source_code.contains("String::from(\"🛒 Cart: Apple\")");
    assert!(has_correct_cart, "Should have 'String::from(\"🛒 Cart: Apple\")' - replace CART_PLACEHOLDER with 🛒 Cart: Apple!");
}

#[test]
fn test_customer1_uses_cart_reference() {
    let source_code = get_source_code();
    let has_correct_customer1 = source_code.contains("let customer1 = &cart;");
    assert!(has_correct_customer1, "Should have 'let customer1 = &cart;' - replace \"PLACEHOLDER_STRING\" with &cart!");
}

#[test]
fn test_customer2_uses_cart_reference() {
    let source_code = get_source_code();
    let has_correct_customer2 = source_code.contains("let customer2 = &cart;");
    assert!(has_correct_customer2, "Should have 'let customer2 = &cart;' - replace \"PLACEHOLDER_STRING\" with &cart!");
}

#[test]
fn test_price_checker_uses_cart_reference() {
    let source_code = get_source_code();
    let has_correct_price_checker = source_code.contains("let price_checker = &cart;");
    assert!(has_correct_price_checker, "Should have 'let price_checker = &cart;' - replace \"PLACEHOLDER_STRING\" with &cart!");
}

#[test]
fn test_cashier_uses_mutable_cart_reference() {
    let source_code = get_source_code();
    let has_correct_cashier = source_code.contains("let cashier = &mut cart;");
    let no_temp_cart = !source_code.contains("temp_cart");
    assert!(has_correct_cashier && no_temp_cart, "Should have 'let cashier = &mut cart;' and remove temp_cart - replace the temp_cart assignment with &mut cart!");
}

#[test]
fn test_push_str_uses_banana() {
    let source_code = get_source_code();
    let has_correct_item = source_code.contains("cashier.push_str(\", Banana\");");
    assert!(has_correct_item, "Should have 'cashier.push_str(\", Banana\");' - replace ITEM_PLACEHOLDER with ', Banana'!");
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