#[cfg(test)]
mod setup;



fn main() {
    // TODO: Create a tuple called 'game_stats' with player name, score, and accuracy
    // Look up tuple syntax and initialization in Rust documentation
    // Use these values: "Player1", 1250, 95.5
    let game_stats = ("Unknown", 0, 0.0);

    // TODO: Access and print each element using tuple indexing
    // Look up how to access tuple elements by index in Rust documentation
    println!("Player: {}", game_stats.0);
    println!("Score: {}", game_stats.1);
    println!("Accuracy: {}%", game_stats.2);

    // TODO: Destructure the tuple into separate variables
    // Look up tuple destructuring and pattern matching in Rust documentation
    let (player, score, accuracy) = game_stats;
    println!(
        "Destructured - Player: {}, Score: {}, Accuracy: {}%",
        player, score, accuracy
    );
}
