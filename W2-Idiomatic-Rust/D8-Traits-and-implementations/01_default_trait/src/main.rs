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
// Research: How to implement the Default trait for custom structs

pub fn create_default_game_config() -> GameConfig {
    // TODO: Create a default game configuration using the Default trait
    // Research: Look up the Default trait in Rust documentation
    GameConfig {
        player_name: "".to_string(),
        difficulty: "".to_string(),
        sound_enabled: false,
        auto_save: false,
        graphics_quality: "".to_string(),
    }
}

pub fn create_custom_player_config(player_name: String) -> GameConfig {
    // TODO: Create a game config with custom player name but default everything else
    // Research: Struct update syntax with Default trait
    GameConfig {
        player_name,
        difficulty: "".to_string(),
        sound_enabled: false,
        auto_save: false,
        graphics_quality: "".to_string(),
    }
}

pub fn create_hard_mode_config() -> GameConfig {
    // TODO: Create a hard difficulty config with high graphics and custom settings
    // Research: Using Default trait with selective field overrides
    GameConfig {
        player_name: "".to_string(),
        difficulty: "Hard".to_string(),
        sound_enabled: false,
        auto_save: false,
        graphics_quality: "High".to_string(),
    }
}

pub fn reset_config_to_defaults(config: &mut GameConfig) {
    // TODO: Reset an existing config back to default values
    // Research: How to replace a struct instance with default values
    config.player_name = "".to_string();
    config.difficulty = "".to_string();
    config.sound_enabled = false;
    config.auto_save = false;
    config.graphics_quality = "".to_string();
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
