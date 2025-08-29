#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[cfg(feature = "solution")]
use solution::*;

#[cfg(not(feature = "solution"))]
use crate::*;

#[test]
fn test_determine_winner_tie() {
    let source_code = get_source_code();
    assert!(source_code.contains("fn determine_winner"), "Should have determine_winner function");

    assert_eq!(determine_winner("rock", "rock"), "It's a tie!");
    assert_eq!(determine_winner("paper", "paper"), "It's a tie!");
    assert_eq!(determine_winner("scissors", "scissors"), "It's a tie!");
}

#[test]
fn test_determine_winner_player_wins() {
    let source_code = get_source_code();
    assert!(source_code.contains("fn determine_winner"), "Should have determine_winner function");

    assert_eq!(determine_winner("rock", "scissors"), "You win!");
    assert_eq!(determine_winner("paper", "rock"), "You win!");
    assert_eq!(determine_winner("scissors", "paper"), "You win!");
}

#[test]
fn test_determine_winner_computer_wins() {
    let source_code = get_source_code();
    assert!(source_code.contains("fn determine_winner"), "Should have determine_winner function");

    assert_eq!(determine_winner("rock", "paper"), "Computer wins!");
    assert_eq!(determine_winner("paper", "scissors"), "Computer wins!");
    assert_eq!(determine_winner("scissors", "rock"), "Computer wins!");
}

#[test]
fn test_capitalize_function() {
    let source_code = get_source_code();
    assert!(source_code.contains("fn capitalize"), "Should have capitalize function");

    assert_eq!(capitalize("rock"), "Rock");
    assert_eq!(capitalize("paper"), "Paper");
    assert_eq!(capitalize("scissors"), "Scissors");
}

#[test]
fn test_has_valid_choices_array() {
    let source_code = get_source_code();
    assert!(
        source_code.contains(r#"let valid_choices = ["rock", "paper", "scissors"]"#),
        "Should have valid_choices array with correct values"
    );
}

#[test]
fn test_has_game_loop() {
    let source_code = get_source_code();
    assert!(source_code.contains("loop {"), "Should have a loop for the game");
}

#[test]
fn test_has_input_validation() {
    let source_code = get_source_code();
    assert!(
        source_code.contains("valid_choices.contains"),
        "Should validate player choice against valid_choices"
    );
    assert!(
        source_code.contains("continue"),
        "Should continue loop on invalid input"
    );
}

#[test]
fn test_has_win_condition() {
    let source_code = get_source_code();
    assert!(
        source_code.contains(r#"if result == "You win!""#) || source_code.contains("if result == \"You win!\""),
        "Should check if player won"
    );
    assert!(
        source_code.contains("break"),
        "Should break loop when player wins"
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
