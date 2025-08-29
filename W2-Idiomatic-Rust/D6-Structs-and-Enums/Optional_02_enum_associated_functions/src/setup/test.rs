#[test]
fn test_game_event_enum_exists() {
    let source_code = get_source_code();
    let has_enum = source_code.contains("enum GameEvent");
    assert!(has_enum, "GameEvent enum should be defined");
}

#[test]
fn test_game_event_has_impl_with_handle_method() {
    let source_code = get_source_code();
    let has_impl = source_code.contains("impl GameEvent");
    let has_method = source_code.contains("fn handle(&self)");
    assert!(has_impl && has_method, "GameEvent should have impl block with handle method");
}

#[test]
fn test_handle_method_uses_match() {
    let source_code = get_source_code();
    let has_match = source_code.contains("match self");
    assert!(has_match, "handle method should use pattern matching on self");
}

#[test]
fn test_game_event_instantiation() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::GameEvent;

        let move_event = GameEvent::PlayerMove { x: 10, y: 20 };
        let chat_event = GameEvent::PlayerChat(String::from("Hello"));
        let exit_event = GameEvent::ExitGame;

        move_event.handle();
        chat_event.handle();
        exit_event.handle();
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
