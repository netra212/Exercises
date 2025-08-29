#[cfg(test)]
mod setup;

use rand::seq::SliceRandom;
use std::io::{self, Write};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


fn main() {
    // TODO: Create array with valid choices: ["rock", "paper", "scissors"]
    // Look up array syntax in Rust documentation
    let valid_choices = ["PLACEHOLDER1", "PLACEHOLDER2"];

    println!("Let's play Rock-Paper-Scissors!");
    let mut rng = rand::thread_rng();

    loop {
        println!("Choose one: rock, paper, or scissors");
        print!("> ");
        io::stdout().flush().unwrap();

        let mut player_choice = String::new();
        io::stdin().read_line(&mut player_choice).unwrap();
        let player_choice = player_choice.trim().to_lowercase();

        // TODO: Add input validation to check if choice is in valid_choices array
        // Look up contains method for arrays in Rust documentation
        if false {
            println!("Invalid choice. Please choose again.");
            continue;
        }

        let computer_choice = valid_choices.choose(&mut rng).unwrap();
        println!("Player chose: {}", capitalize(&player_choice));
        println!("Computer chose: {}", capitalize(computer_choice));

        let result = determine_winner(&player_choice, computer_choice);
        println!("{}", result);

        // TODO: Add win condition - break loop when player wins
        // Look up string comparison and break statements in Rust documentation
        if false {
            println!("Congratulations! You won the game!");
            break;
        }
    }
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


// TODO: Implement the determine_winner function
// Look up match statements and if-else logic in Rust documentation
// Parameters: player_choice: &str, computer_choice: &str
// Return: &'static str with one of: "It's a tie!", "You win!", "Computer wins!"
fn determine_winner(player_choice: &str, computer_choice: &str) -> &'static str {
    "Computer wins!"
}

// TODO: Implement the capitalize function
// Look up string methods and iterators in Rust documentation
// Should capitalize the first letter of a string
fn capitalize(s: &str) -> String {
    s.to_string()
}
