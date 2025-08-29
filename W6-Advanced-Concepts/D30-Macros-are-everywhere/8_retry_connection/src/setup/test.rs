#[test]
fn test_retry_macro_exists() {
    let source_code = get_source_code();
    let has_macro = source_code.contains("macro_rules!") && source_code.contains("retry");
    assert!(has_macro, "retry! macro should be defined using macro_rules!");
}

#[test]
fn test_retry_macro_syntax() {
    let source_code = get_source_code();
    let has_code_expr = source_code.contains("$code:expr");
    let has_times_param = source_code.contains("times:") && source_code.contains("$n");
    assert!(has_code_expr && has_times_param,
            "retry! macro should accept $code:expr and times: $n parameters");
}

#[test]
fn test_retry_macro_loop_logic() {
    let source_code = get_source_code();
    let has_for_loop = source_code.contains("for") && source_code.contains("attempt");
    let has_match = source_code.contains("match") && source_code.contains("$code");
    let has_ok_handling = source_code.contains("Ok(");
    let has_err_handling = source_code.contains("Err(");
    assert!(has_for_loop && has_match && has_ok_handling && has_err_handling,
            "retry! macro should use a for loop with match to handle Ok and Err cases");
}

#[test]
fn test_unstable_operation_function() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::unstable_operation;

        // Run multiple times to test randomness
        let mut has_success = false;
        let mut has_failure = false;

        for _ in 0..20 {
            match unstable_operation() {
                Ok(msg) => {
                    has_success = true;
                    assert!(msg.contains("Success"), "Success message should contain 'Success'");
                }
                Err(err) => {
                    has_failure = true;
                    assert!(err.contains("failed") || err.contains("Connection"),
                            "Error message should be meaningful");
                }
            }
            if has_success && has_failure {
                break;
            }
        }

        assert!(has_success || has_failure,
                "unstable_operation should return either Ok or Err");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_function = source_code.contains("fn unstable_operation");
        let has_result_return = source_code.contains("Result<");
        let has_random = source_code.contains("rand::random") || source_code.contains("random::<bool>");
        assert!(has_function && has_result_return,
                "unstable_operation function should return a Result type");
        assert!(has_random,
                "unstable_operation should use rand::random for randomness");
    }
}

#[test]
fn test_main_uses_retry_macro() {
    let source_code = get_source_code();
    let uses_retry = source_code.contains("retry!(") && source_code.contains("unstable_operation()");
    let has_times_3 = source_code.contains("times: 3") || source_code.contains("times:3");
    assert!(uses_retry && has_times_3,
            "main should use retry! macro with unstable_operation() and times: 3");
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
