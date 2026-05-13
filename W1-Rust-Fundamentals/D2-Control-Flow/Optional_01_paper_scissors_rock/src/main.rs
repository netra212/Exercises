#[cfg(test)]
mod setup;

use rand::seq::SliceRandom;
use std::io::{self, Write};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    // TODO: Create array with valid choices: ["rock", "paper", "scissors"]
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

        // TODO: Validate that the player's choice is in valid_choices
        if false {
            println!("Invalid choice. Please choose again.");
            continue;
        }

        let computer_choice = valid_choices.choose(&mut rng).unwrap();
        println!("Player chose: {}", capitalize(&player_choice));
        println!("Computer chose: {}", capitalize(computer_choice));

        let result = determine_winner(&player_choice, computer_choice);
        println!("{}", result);

        // TODO: Break the loop when the player wins
        if false {
            println!("Congratulations! You won the game!");
            break;
        }
    }
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


// TODO: Implement determine_winner — return "It's a tie!", "You win!", or "Computer wins!"
fn determine_winner(player_choice: &str, computer_choice: &str) -> &'static str {
    "Computer wins!"
}

// TODO: Implement capitalize — return the string with its first letter uppercased
fn capitalize(s: &str) -> String {
    s.to_string()
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// valid_choices / validation:
//   - Arrays and slices have a method to check whether a value is present
//   - Look up: contains method, slice methods
//
// determine_winner:
//   - Use a match expression covering tie, all winning combos, and the default case
//   - Look up: match expressions, tuple patterns
//
// capitalize:
//   - Split the string into its first character and the rest, then recombine
//   - Look up: chars, to_uppercase, string slicing
