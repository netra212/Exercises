#[cfg(test)]
mod setup;

// TODO. variant example to have struct inside the enum instead of just a value.

// Define a game event enum with associated data
enum GameEvent {
    PlayerMove { x: i32, y: i32 },
    PlayerChat(String),
    EnemySpotted { enemy_id: u32, at_x: i32, at_y: i32 },
    PlaySound(String),
    ExitGame,
}

// Implement handling logic for each event
impl GameEvent {
    fn handle(&self) {
        match self {
            GameEvent::PlayerMove { x, y } => {
                println!("Player moves to position ({}, {}).", x, y);
            }
            GameEvent::PlayerChat(message) => {
                println!("Player says: \"{}\"", message);
            }
            GameEvent::EnemySpotted {
                enemy_id,
                at_x,
                at_y,
            } => {
                println!("Enemy {} spotted at ({}, {})!", enemy_id, at_x, at_y);
            }
            GameEvent::PlaySound(sound_name) => {
                println!("Playing sound effect: '{}'", sound_name);
            }
            GameEvent::ExitGame => {
                println!("Game is exiting. Saving progress...");
            }
        }
    }
}

fn main() {
    // Simulated game event queue
    let events = vec![
        GameEvent::PlayerMove { x: 5, y: 10 },
        GameEvent::PlayerChat(String::from("Anyone here?")),
        GameEvent::EnemySpotted {
            enemy_id: 42,
            at_x: 8,
            at_y: 12,
        },
        GameEvent::PlaySound(String::from("explosion.wav")),
        GameEvent::ExitGame,
    ];

    // Handle all game events
    for event in events {
        event.handle();
    }
}
