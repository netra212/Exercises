#[test]
fn test_default_trait_usage() {
    let source_code = get_source_code();
    let has_default_usage = source_code.contains("::default()") || source_code.contains(".default()");
    assert!(has_default_usage, "create_default_game_config should use the Default trait");
}

#[test]
fn test_create_default_game_config() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::create_default_game_config;
        let config = create_default_game_config();
        assert_eq!(config.player_name, "Player1");
        assert_eq!(config.difficulty, "Normal");
        assert_eq!(config.sound_enabled, true);
        assert_eq!(config.auto_save, true);
        assert_eq!(config.graphics_quality, "Medium");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::create_default_game_config;
        let config = create_default_game_config();
        // Basic structure validation
        assert!(!config.player_name.is_empty(), "Config should have a player name");
        assert!(!config.difficulty.is_empty(), "Config should have a difficulty setting");
        assert!(!config.graphics_quality.is_empty(), "Config should have graphics quality setting");
    }
}

#[test]
fn test_struct_update_syntax_usage() {
    let source_code = get_source_code();
    let has_struct_update = source_code.contains("..") && source_code.contains("default()");
    assert!(has_struct_update, "create_custom_player_config should use struct update syntax with Default");
}

#[test]
fn test_create_custom_player_config() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::create_custom_player_config;
        let config = create_custom_player_config("TestPlayer".to_string());
        assert_eq!(config.player_name, "TestPlayer");
        assert_eq!(config.difficulty, "Normal"); // Should be default
        assert_eq!(config.sound_enabled, true); // Should be default
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::create_custom_player_config;
        let config = create_custom_player_config("TestPlayer".to_string());
        assert_eq!(config.player_name, "TestPlayer", "Should use the provided player name");
        // Other fields should use defaults (we don't test exact values in student mode)
    }
}

#[test]
fn test_create_hard_mode_config() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::create_hard_mode_config;
        let config = create_hard_mode_config();
        assert_eq!(config.difficulty, "Hard");
        assert_eq!(config.graphics_quality, "High");
        assert_eq!(config.player_name, "Player1"); // Should be default
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::create_hard_mode_config;
        let config = create_hard_mode_config();
        assert_eq!(config.difficulty, "Hard", "Should set difficulty to Hard");
        assert_eq!(config.graphics_quality, "High", "Should set graphics to High");
    }
}

#[test]
fn test_reset_config_to_defaults() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::{reset_config_to_defaults, create_default_game_config};
        let mut config = create_default_game_config();
        config.player_name = "ModifiedPlayer".to_string();
        config.difficulty = "Insane".to_string();

        reset_config_to_defaults(&mut config);

        assert_eq!(config.player_name, "Player1");
        assert_eq!(config.difficulty, "Normal");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{reset_config_to_defaults, create_default_game_config};
        let mut config = create_default_game_config();
        let original_player = config.player_name.clone();
        config.player_name = "ModifiedPlayer".to_string();

        reset_config_to_defaults(&mut config);

        assert_eq!(config.player_name, original_player, "Should reset to default player name");
    }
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