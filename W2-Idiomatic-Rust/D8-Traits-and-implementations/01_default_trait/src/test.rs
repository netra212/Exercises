use super::{
    create_custom_player_config, create_default_game_config, create_hard_mode_config,
    reset_config_to_defaults, GameConfig,
};

#[test]
fn test_create_default_game_config() {
    let config = create_default_game_config();

    assert_eq!(config.player_name, "Player1");
    assert_eq!(config.difficulty, "Normal");
    assert_eq!(config.sound_enabled, true);
    assert_eq!(config.auto_save, true);
    assert_eq!(config.graphics_quality, "Medium");
}

#[test]
fn test_create_custom_player_config() {
    let config = create_custom_player_config("Alice".to_string());

    assert_eq!(config.player_name, "Alice");
    assert_eq!(config.difficulty, "Normal");
    assert_eq!(config.sound_enabled, true);
    assert_eq!(config.auto_save, true);
    assert_eq!(config.graphics_quality, "Medium");
}

#[test]
fn test_create_hard_mode_config() {
    let config = create_hard_mode_config();

    assert_eq!(config.player_name, "Player1");
    assert_eq!(config.difficulty, "Hard");
    assert_eq!(config.sound_enabled, true);
    assert_eq!(config.auto_save, true);
    assert_eq!(config.graphics_quality, "High");
}

#[test]
fn test_reset_config_to_defaults() {
    let mut config = GameConfig {
        player_name: "Bob".to_string(),
        difficulty: "Easy".to_string(),
        sound_enabled: false,
        auto_save: false,
        graphics_quality: "Low".to_string(),
    };

    reset_config_to_defaults(&mut config);

    assert_eq!(config.player_name, "Player1");
    assert_eq!(config.difficulty, "Normal");
    assert_eq!(config.sound_enabled, true);
    assert_eq!(config.auto_save, true);
    assert_eq!(config.graphics_quality, "Medium");
}
