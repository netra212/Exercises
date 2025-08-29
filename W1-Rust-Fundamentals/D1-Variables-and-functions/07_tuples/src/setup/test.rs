#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_tuple_declaration() {
    let source_code = get_source_code();
    let has_game_stats = source_code.contains("let game_stats = (\"Player1\", 1250, 95.5)")
                        && !source_code.contains("\"Unknown\"");
    assert!(has_game_stats, "Should declare game_stats tuple with exact values (\"Player1\", 1250, 95.5), not placeholders");
}

#[test]
fn test_tuple_access_with_dot_notation() {
    let source_code = get_source_code();
    let has_dot_zero = source_code.contains("game_stats.0");
    let has_dot_one = source_code.contains("game_stats.1");
    let has_dot_two = source_code.contains("game_stats.2");
    assert!(has_dot_zero, "Should access first element with game_stats.0");
    assert!(has_dot_one, "Should access second element with game_stats.1");
    assert!(has_dot_two, "Should access third element with game_stats.2");
}

#[test]
fn test_tuple_destructuring() {
    let source_code = get_source_code();
    let has_destructuring = source_code.contains("let (player, score, accuracy) = game_stats");
    assert!(has_destructuring, "Should destructure tuple with let (player, score, accuracy) = game_stats");
}

#[test]
fn test_destructured_variables_usage() {
    let source_code = get_source_code();
    let uses_player = source_code.contains("player,");
    let uses_score = source_code.contains("score,");
    let uses_accuracy = source_code.contains("accuracy");
    assert!(uses_player && uses_score && uses_accuracy, "Should use destructured variables player, score, and accuracy");
}

#[test]
fn test_tuple_syntax() {
    let source_code = get_source_code();
    let has_tuple_syntax = source_code.contains("= (") && source_code.contains(");");
    assert!(has_tuple_syntax, "Should use proper tuple syntax with parentheses (...)");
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