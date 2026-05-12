use app::domain::post::post_services::PostDto;

// ============================================================
// PostDto Struct Tests
// ============================================================

#[test]
fn test_post_dto_has_required_fields() {
    let post = PostDto {
        id: 1,
        title: "Test Post".to_string(),
        body: "Test Body".to_string(),
        user_id: 10,
    };

    assert_eq!(post.id, 1);
    assert_eq!(post.title, "Test Post");
    assert_eq!(post.body, "Test Body");
    assert_eq!(post.user_id, 10);
}

#[test]
fn test_post_dto_serialization() {
    let post = PostDto {
        id: 1,
        title: "Test Post".to_string(),
        body: "Test Body".to_string(),
        user_id: 10,
    };

    let json = serde_json::to_string(&post).unwrap();
    assert!(json.contains("\"id\":1"));
    assert!(json.contains("\"title\":\"Test Post\""));
    assert!(json.contains("\"body\":\"Test Body\""));
    assert!(json.contains("\"userId\":10"));
}

#[test]
fn test_post_dto_deserialization() {
    let json = r#"{"id":1,"title":"Test Post","body":"Test Body","userId":10}"#;
    let post: PostDto = serde_json::from_str(json).unwrap();

    assert_eq!(post.id, 1);
    assert_eq!(post.title, "Test Post");
    assert_eq!(post.body, "Test Body");
    assert_eq!(post.user_id, 10);
}

#[test]
fn test_post_dto_user_id_field_renamed() {
    // Test that userId in JSON maps to user_id in struct
    let json = r#"{"id":1,"title":"Test","body":"Body","userId":99}"#;
    let post: PostDto = serde_json::from_str(json).unwrap();

    assert_eq!(post.user_id, 99, "userId from JSON should map to user_id field");
}

// ============================================================
// PostDto Trait Implementation Tests
// ============================================================

#[test]
fn test_post_dto_clone() {
    let post1 = PostDto {
        id: 1,
        title: "Test".to_string(),
        body: "Body".to_string(),
        user_id: 10,
    };

    let post2 = post1.clone();

    assert_eq!(post1.id, post2.id);
    assert_eq!(post1.title, post2.title);
    assert_eq!(post1.body, post2.body);
    assert_eq!(post1.user_id, post2.user_id);
}

#[test]
fn test_post_dto_partial_eq() {
    let post1 = PostDto {
        id: 1,
        title: "Test".to_string(),
        body: "Body".to_string(),
        user_id: 10,
    };

    let post2 = PostDto {
        id: 1,
        title: "Test".to_string(),
        body: "Body".to_string(),
        user_id: 10,
    };

    let post3 = PostDto {
        id: 2,
        title: "Different".to_string(),
        body: "Body".to_string(),
        user_id: 10,
    };

    assert_eq!(post1, post2, "Posts with same values should be equal");
    assert_ne!(post1, post3, "Posts with different values should not be equal");
}

// ============================================================
// PostDto Edge Case Tests
// ============================================================

#[test]
fn test_post_dto_with_empty_strings() {
    let post = PostDto {
        id: 1,
        title: String::new(),
        body: String::new(),
        user_id: 10,
    };

    assert_eq!(post.title, "");
    assert_eq!(post.body, "");
}

#[test]
fn test_post_dto_with_long_text() {
    let long_title = "A".repeat(1000);
    let long_body = "B".repeat(5000);

    let post = PostDto {
        id: 1,
        title: long_title.clone(),
        body: long_body.clone(),
        user_id: 10,
    };

    assert_eq!(post.title.len(), 1000);
    assert_eq!(post.body.len(), 5000);
}

#[test]
fn test_post_dto_serialization_deserialization_roundtrip() {
    let original = PostDto {
        id: 42,
        title: "Original Post".to_string(),
        body: "Original Body".to_string(),
        user_id: 123,
    };

    // Serialize to JSON
    let json = serde_json::to_string(&original).unwrap();

    // Deserialize back
    let deserialized: PostDto = serde_json::from_str(&json).unwrap();

    // Should be equal
    assert_eq!(original, deserialized);
}
