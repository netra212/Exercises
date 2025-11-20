#[cfg(test)]
mod setup;

#[derive(Debug, Clone)]
pub struct GameConfig {
    pub player_name: String,
    pub difficulty: String,
    pub sound_enabled: bool,
    pub auto_save: bool,
    pub graphics_quality: String,
}

// TODO: Implement Default trait for GameConfig
// The default values should be:
// - player_name: Should begin with the player's name set to "Player1"
// - difficulty: By default, the difficulty level starts at "Normal"
// - sound_enabled: Sound is turned on when the game launch
// - auto_save: The game automatically saves progress unless the user disables it
// - graphics_quality: Graphics are initially configured to use the "Medium" quality setting
// Research: How to implement the Default trait for custom structs

pub fn create_default_game_config() -> GameConfig {
    // TODO: Create a default game configuration using the Default trait
    // Hint: Use GameConfig::default()
    // Research: Look up the Default trait in Rust documentation
    todo!("Implement using Default trait")
}

pub fn create_custom_player_config(player_name: String) -> GameConfig {
    // TODO: Create a game config with custom player name but default everything else
    // Hint: Use struct update syntax with ..GameConfig::default()
    // Research: Struct update syntax with Default trait
    todo!("Implement using struct update syntax")
}

pub fn create_hard_mode_config() -> GameConfig {
    // TODO: Create a hard difficulty config with high graphics and custom settings
    // Hint: Override difficulty="Hard" and graphics_quality="High", use defaults for the rest
    // Research: Using Default trait with selective field overrides
    todo!("Implement using struct update syntax")
}

pub fn reset_config_to_defaults(config: &mut GameConfig) {
    // TODO: Reset an existing config back to default values
    // Research: How to replace a struct instance with default values
    todo!("Implement using Default trait")
}

fn main() {
    println!("=== Game Configuration with Default Trait ===");

    let default_config = create_default_game_config();
    println!("Default config: {:?}", default_config);

    let custom_player = create_custom_player_config("Alice".to_string());
    println!("Custom player config: {:?}", custom_player);

    let hard_mode = create_hard_mode_config();
    println!("Hard mode config: {:?}", hard_mode);

    let mut user_config = GameConfig {
        player_name: "Bob".to_string(),
        difficulty: "Easy".to_string(),
        sound_enabled: false,
        auto_save: false,
        graphics_quality: "Low".to_string(),
    };
    println!("Before reset: {:?}", user_config);
    reset_config_to_defaults(&mut user_config);
    println!("After reset: {:?}", user_config);
}
