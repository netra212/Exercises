#[cfg(test)]
mod setup;

fn main() {
    // TODO: Create a tuple called 'game_stats' with values "Player1", 1250, 95.5
    let game_stats = ("Unknown", 0, 0.0);

    // TODO: Access and print each element using tuple indexing
    println!("Player: {}", game_stats.0);
    println!("Score: {}", game_stats.1);
    println!("Accuracy: {}%", game_stats.2);

    // TODO: Destructure the tuple into separate variables
    let (player, score, accuracy) = game_stats;
    println!(
        "Destructured - Player: {}, Score: {}, Accuracy: {}%",
        player, score, accuracy
    );
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// game_stats tuple:
//   - Tuples group multiple values of different types with `(val1, val2, ...)`
//   - Look up: tuple syntax, tuple indexing (.0, .1, .2)
//
// destructuring:
//   - Pattern matching on the left side of `let` unpacks a tuple
//   - Look up: tuple destructuring, pattern matching
