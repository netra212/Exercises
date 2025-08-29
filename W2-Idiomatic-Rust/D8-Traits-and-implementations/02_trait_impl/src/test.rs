use super::{Cat, Dog, Sound};

#[test]
fn test_dog_sound() {
    let dog = Dog::new("Fido".to_string());
    assert_eq!(dog.name, "Fido");

    // We can't directly test the println! output, but we can ensure the method doesn't panic
    dog.make_some_noise();
}

#[test]
fn test_cat_sound() {
    let cat = Cat::new("Whiskers".to_string());
    assert_eq!(cat.name, "Whiskers");

    // We can't directly test the println! output, but we can ensure the method doesn't panic
    cat.make_some_noise();
}
