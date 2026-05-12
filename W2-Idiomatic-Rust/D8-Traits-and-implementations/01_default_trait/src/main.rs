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
// Default values: player_name="Player1", difficulty="Normal", sound_enabled=true,
// auto_save=true, graphics_quality="Medium"

pub fn create_default_game_config() -> GameConfig {
    // TODO: Create a default game configuration using the Default trait
    todo!("Implement using Default trait")
}

pub fn create_custom_player_config(player_name: String) -> GameConfig {
    // TODO: Create a game config with custom player name but default everything else
    todo!("Implement using struct update syntax")
}

pub fn create_hard_mode_config() -> GameConfig {
    // TODO: Create a hard difficulty config (difficulty="Hard", graphics_quality="High")
    todo!("Implement using struct update syntax")
}

pub fn reset_config_to_defaults(config: &mut GameConfig) {
    // TODO: Reset an existing config back to default values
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// Default trait impl:
//   - Implement `impl Default for GameConfig` and return a GameConfig with the specified values
//   - Look up: Default trait, impl Default
//
// create_default_game_config:
//   - Call GameConfig::default()
//   - Look up: Default::default(), trait method calls
//
// create_custom_player_config:
//   - Use struct update syntax: GameConfig { player_name, ..GameConfig::default() }
//   - Look up: struct update syntax (..)
//
// create_hard_mode_config:
//   - Override specific fields using struct update syntax
//   - Look up: struct update syntax with multiple overrides
//
// reset_config_to_defaults:
//   - Assign *config = GameConfig::default()
//   - Look up: dereferencing mutable references, assignment
